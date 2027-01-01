use crate::models::ExternalGame;
use serde::Deserialize;
use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

#[derive(Debug, Deserialize)]
struct EpicManifest {
    #[serde(rename = "AppName")]
    app_name: Option<String>,

    #[serde(rename = "DisplayName")]
    display_name: Option<String>,

    #[serde(rename = "InstallLocation")]
    install_location: Option<String>,

    #[serde(rename = "LaunchExecutable")]
    launch_executable: Option<String>,

    #[serde(rename = "CatalogNamespace")]
    catalog_namespace: Option<String>,

    #[serde(rename = "CatalogItemId")]
    catalog_item_id: Option<String>,

    #[serde(rename = "bIsIncompleteInstall")]
    incomplete_install: Option<bool>,
}

struct KnownEpicGame {
    id: &'static str,
    name: &'static str,
    catalog_namespace: &'static str,
    catalog_item_id: &'static str,
    /// Wide cover art used when the local Epic catalog cache is missing.
    fallback_banner: Option<&'static str>,
    relative_executables: &'static [&'static str],
}

/// Epic games installed without launcher manifests are found by folder layout.
const KNOWN_GAMES: &[KnownEpicGame] = &[KnownEpicGame {
    id: "Fortnite",
    name: "Fortnite",
    catalog_namespace: "fn",
    catalog_item_id: "4fe75bbc5a674f4f9b356b5c90567da5",
    fallback_banner: Some(
        "https://cdn1.epicgames.com/item/fn/FNBR_0308_Winterfest_2026_FN_Logo_EGS_Launcher_Blade_2560x1440_2560x1440-4f624af60d624af1899b45a13f78a32b",
    ),
    relative_executables: &[
        r"FortniteGame\Binaries\Win64\FortniteLauncher.exe",
        r"FortniteGame\Binaries\Win64\FortniteClient-Win64-Shipping.exe",
    ],
}];

#[derive(Clone)]
struct CatalogArt {
    id: String,
    title: String,
    banner: Option<String>,
    cover: Option<String>,
    logo: Option<String>,
}

#[derive(Deserialize)]
struct KeyImage {
    #[serde(rename = "type")]
    image_type: Option<String>,
    url: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
}

fn catalog_cache_path() -> Option<PathBuf> {
    let local_app_data = env::var_os("LOCALAPPDATA")?;
    Some(
        PathBuf::from(local_app_data)
            .join(r"com.epicgames.eglv2\cache\prod\catalog-cache.json"),
    )
}

/// Parsed catalog art, keyed by the cache file's modified time.
static CATALOG_ART_CACHE: OnceLock<Mutex<(Option<SystemTime>, Vec<CatalogArt>)>> =
    OnceLock::new();

/// Reads cover image URLs from the Epic launcher's local catalog cache.
/// This file stores the `keyImages` (store pictures) for each catalog item.
fn load_catalog_art() -> Vec<CatalogArt> {
    let Some(path) = catalog_cache_path() else {
        return Vec::new();
    };

    let modified = fs::metadata(&path).and_then(|meta| meta.modified()).ok();
    let cache = CATALOG_ART_CACHE.get_or_init(|| Mutex::new((None, Vec::new())));

    if let Ok(guard) = cache.lock()
        && modified.is_some()
        && guard.0 == modified
    {
        return guard.1.clone();
    }

    let Ok(content) = fs::read_to_string(&path) else {
        return Vec::new();
    };

    let Ok(value) = serde_json::from_str::<serde_json::Value>(&content) else {
        return Vec::new();
    };

    let Some(items) = value.get("items").and_then(|items| items.as_object()) else {
        return Vec::new();
    };

    let mut art = Vec::new();

    for wrapper in items.values() {
        let Some(item) = wrapper.get("item") else {
            continue;
        };

        let Some(id) = item.get("id").and_then(|id| id.as_str()) else {
            continue;
        };

        let title = item
            .get("title")
            .and_then(|title| title.as_str())
            .unwrap_or("")
            .to_string();

        let images: Vec<KeyImage> = item
            .get("keyImages")
            .cloned()
            .and_then(|images| serde_json::from_value(images).ok())
            .unwrap_or_default();

        let pick = |wanted_type: &str| -> Option<String> {
            images
                .iter()
                .filter(|image| {
                    image.image_type.as_deref() == Some(wanted_type)
                        && image.url.is_some()
                })
                .max_by_key(|image| {
                    let width = image.width.unwrap_or(0);
                    let height = image.height.unwrap_or(0);
                    width.saturating_mul(height)
                })
                .and_then(|image| image.url.clone())
        };

        art.push(CatalogArt {
            id: id.to_string(),
            title,
            banner: pick("DieselGameBox"),
            cover: pick("DieselGameBoxTall"),
            logo: pick("DieselGameBoxLogo"),
        });
    }

    if let Ok(mut guard) = cache.lock() {
        *guard = (modified, art.clone());
    }

    art
}

fn catalog_art_for(
    art: &[CatalogArt],
    catalog_id: Option<&str>,
    title: &str,
) -> (Option<String>, Option<String>, Option<String>) {
    let find = |entry: &&CatalogArt| -> bool {
        if let Some(catalog_id) = catalog_id {
            return entry.id.eq_ignore_ascii_case(catalog_id);
        }

        entry.title.eq_ignore_ascii_case(title)
    };

    if let Some(catalog_id) = catalog_id {
        if let Some(entry) = art.iter().find(|entry| entry.id.eq_ignore_ascii_case(catalog_id)) {
            return (entry.banner.clone(), entry.cover.clone(), entry.logo.clone());
        }
    }

    match art.iter().find(find) {
        Some(entry) => (entry.banner.clone(), entry.cover.clone(), entry.logo.clone()),
        None => (None, None, None),
    }
}

const LIBRARY_SUBFOLDERS: &[&str] = &[
    "Epic Games",
    r"Program Files\Epic Games",
    r"Program Files (x86)\Epic Games",
];

fn non_empty(value: &Option<String>) -> Option<&str> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

/// Epic keeps installed game manifests as JSON in ProgramData.
/// We read them directly; no registry tools or shell commands are used.
fn manifests_dir() -> Option<PathBuf> {
    let relative = ["Epic", "EpicGamesLauncher", "Data", "Manifests"];
    let build = |root: PathBuf| {
        relative.iter().fold(root, |path, part| path.join(part))
    };

    if let Some(program_data) = env::var_os("PROGRAMDATA") {
        let candidate = build(PathBuf::from(program_data));

        if candidate.is_dir() {
            return Some(candidate);
        }
    }

    let fallback = build(PathBuf::from(r"C:\ProgramData"));

    fallback.is_dir().then_some(fallback)
}

fn read_manifests(dir: &Path) -> Vec<EpicManifest> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };

    let mut manifests = Vec::new();

    for entry in entries.flatten() {
        let path = entry.path();

        if path.extension().and_then(|ext| ext.to_str()) != Some("item") {
            continue;
        }

        let Ok(content) = fs::read_to_string(&path) else {
            continue;
        };

        if let Ok(manifest) = serde_json::from_str::<EpicManifest>(&content) {
            manifests.push(manifest);
        }
    }

    manifests
}

fn drive_roots() -> Vec<PathBuf> {
    use windows_sys::Win32::Storage::FileSystem::GetLogicalDrives;

    let mask = unsafe { GetLogicalDrives() };

    (0..26u32)
        .filter(|index| (mask & (1 << index)) != 0)
        .map(|index| PathBuf::from(format!("{}:\\", (b'A' + index as u8) as char)))
        .collect()
}

fn library_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    let mut seen = HashSet::new();

    for drive in drive_roots() {
        for subfolder in LIBRARY_SUBFOLDERS {
            let candidate = drive.join(subfolder);

            if !candidate.is_dir() {
                continue;
            }

            if seen.insert(candidate.clone()) {
                roots.push(candidate);
            }
        }
    }

    roots
}

fn find_known_games(roots: &[PathBuf], catalog_art: &[CatalogArt]) -> Vec<ExternalGame> {
    let mut games = Vec::new();

    for root in roots {
        let Ok(entries) = fs::read_dir(root) else {
            continue;
        };

        for entry in entries.flatten() {
            let install_path = entry.path();

            if !install_path.is_dir() {
                continue;
            }

            let folder_name = install_path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("");

            for known in KNOWN_GAMES {
                if !folder_name.eq_ignore_ascii_case(known.id) {
                    continue;
                }

                let executable = known
                    .relative_executables
                    .iter()
                    .map(|relative| install_path.join(relative))
                    .find(|path| path.is_file());

                let Some(executable) = executable else {
                    continue;
                };

                let (banner, _cover, logo) =
                    catalog_art_for(catalog_art, Some(known.catalog_item_id), known.name);
                let banner = banner.or_else(|| known.fallback_banner.map(str::to_string));

                games.push(ExternalGame {
                    id: known.id.to_string(),
                    name: known.name.to_string(),
                    platform: "epic".to_string(),
                    install_path: install_path.to_string_lossy().to_string(),
                    executable_path: executable.to_string_lossy().to_string(),
                    installed: true,
                    background: banner.clone(),
                    banner,
                    logo,
                });
            }
        }
    }

    games
}

fn find_generic_games(
    roots: &[PathBuf],
    seen_ids: &mut HashSet<String>,
    catalog_art: &[CatalogArt],
) -> Vec<ExternalGame> {
    let mut games = Vec::new();

    for root in roots {
        let Ok(entries) = fs::read_dir(root) else {
            continue;
        };

        for entry in entries.flatten() {
            let install_path = entry.path();

            if !install_path.is_dir() {
                continue;
            }

            let Some(folder_name) = install_path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };

            let executable = install_path.join(format!("{folder_name}.exe"));

            if !executable.is_file() || !seen_ids.insert(folder_name.to_string()) {
                continue;
            }

            let (banner, _cover, logo) =
                catalog_art_for(catalog_art, None, folder_name);

            games.push(ExternalGame {
                id: folder_name.to_string(),
                name: folder_name.to_string(),
                platform: "epic".to_string(),
                install_path: install_path.to_string_lossy().to_string(),
                executable_path: executable.to_string_lossy().to_string(),
                installed: true,
                background: banner.clone(),
                banner,
                logo,
            });
        }
    }

    games
}

pub fn detect_epic_games() -> Vec<ExternalGame> {
    let mut games = Vec::new();
    let mut seen = HashSet::new();
    let catalog_art = load_catalog_art();

    if let Some(dir) = manifests_dir() {
        for manifest in read_manifests(&dir) {
            if manifest.incomplete_install == Some(true) {
                continue;
            }

            let Some(app_name) = non_empty(&manifest.app_name) else {
                continue;
            };

            let Some(launch_executable) = non_empty(&manifest.launch_executable) else {
                continue;
            };

            let Some(install_location) = non_empty(&manifest.install_location) else {
                continue;
            };

            let install_path = PathBuf::from(install_location);

            if !install_path.is_dir() {
                continue;
            }

            let executable_path = install_path.join(launch_executable);

            if !executable_path.is_file() {
                continue;
            }

            if !seen.insert(app_name.to_string()) {
                continue;
            }

            let name = non_empty(&manifest.display_name)
                .unwrap_or(app_name)
                .to_string();

            let (banner, _cover, logo) = catalog_art_for(
                &catalog_art,
                non_empty(&manifest.catalog_item_id),
                &name,
            );

            games.push(ExternalGame {
                id: app_name.to_string(),
                name,
                platform: "epic".to_string(),
                install_path: install_path.to_string_lossy().to_string(),
                executable_path: executable_path.to_string_lossy().to_string(),
                installed: true,
                background: banner.clone(),
                banner,
                logo,
            });
        }
    }

    // Fallback for installs without launcher manifests (for example a copied
    // or manually placed Epic library folder on another drive).
    let roots = library_roots();

    for game in find_known_games(&roots, &catalog_art) {
        if seen.insert(game.id.clone()) {
            games.push(game);
        }
    }

    games.extend(find_generic_games(&roots, &mut seen, &catalog_art));

    games.sort_by_cached_key(|game| game.name.to_lowercase());
    games
}

fn launcher_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();

    if let Some(local_app_data) = env::var_os("LOCALAPPDATA") {
        paths.push(
            PathBuf::from(local_app_data)
                .join(r"Epic Games\Launcher\EpicGamesLauncher.exe"),
        );
    }

    for drive in drive_roots() {
        paths.push(drive.join(
            r"Program Files (x86)\Epic Games\Launcher\Portal\Binaries\Win32\EpicGamesLauncher.exe",
        ));
        paths.push(drive.join(
            r"Program Files\Epic Games\Launcher\Portal\Binaries\Win32\EpicGamesLauncher.exe",
        ));
    }

    paths
}

fn try_epic_url(url: &str) -> bool {
    if open_target(url).is_ok() {
        return true;
    }

    // The protocol handler may be missing (for example on a custom launcher
    // install path), so start the launcher executable with the URL argument.
    for launcher in launcher_paths() {
        if !launcher.is_file() {
            continue;
        }

        if std::process::Command::new(&launcher).arg(url).spawn().is_ok() {
            return true;
        }
    }

    false
}

fn launch_url(namespace: &str, item_id: &str, app_name: &str) -> String {
    format!(
        "com.epicgames.launcher://apps/{}%3A{}%3A{}?action=launch&silent=true",
        namespace, item_id, app_name
    )
}

pub fn launch_epic_game(game_id: &str) -> Result<(), String> {
    if let Some(dir) = manifests_dir()
        && let Some(manifest) = read_manifests(&dir)
            .into_iter()
            .find(|manifest| non_empty(&manifest.app_name) == Some(game_id))
    {
        let app_name = non_empty(&manifest.app_name).unwrap_or(game_id);
        let install_location = non_empty(&manifest.install_location)
            .ok_or_else(|| "Epic game install location is missing".to_string())?;
        let executable = non_empty(&manifest.launch_executable)
            .map(|exe| PathBuf::from(install_location).join(exe));

        if let (Some(namespace), Some(item_id)) = (
            non_empty(&manifest.catalog_namespace),
            non_empty(&manifest.catalog_item_id),
        ) && try_epic_url(&launch_url(namespace, item_id, app_name))
        {
            return Ok(());
        }

        if let Some(executable) = executable
            && executable.is_file()
        {
            return start_executable(&executable, Path::new(install_location));
        }

        return Err("Failed to launch Epic game".to_string());
    }

    // No manifest: use the folder detection result.
    let game = detect_epic_games()
        .into_iter()
        .find(|game| game.id == game_id)
        .ok_or_else(|| format!("Epic game not found: {game_id}"))?;

    if let Some(known) = KNOWN_GAMES
        .iter()
        .find(|known| known.id.eq_ignore_ascii_case(game_id))
        && try_epic_url(&launch_url(
            known.catalog_namespace,
            known.catalog_item_id,
            known.id,
        ))
    {
        return Ok(());
    }

    let executable = PathBuf::from(&game.executable_path);

    if !executable.is_file() {
        return Err("Epic game executable not found".to_string());
    }

    start_executable(&executable, Path::new(&game.install_path))
}

fn start_executable(executable: &Path, workdir: &Path) -> Result<(), String> {
    if open_target(&executable.to_string_lossy()).is_ok() {
        return Ok(());
    }

    std::process::Command::new(executable)
        .current_dir(workdir)
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("Failed to launch Epic game: {error}"))
}

fn open_target(target: &str) -> Result<(), String> {
    use std::ptr;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let operation: Vec<u16> = "open".encode_utf16().chain(std::iter::once(0)).collect();
    let file: Vec<u16> = target.encode_utf16().chain(std::iter::once(0)).collect();

    let result = unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            operation.as_ptr(),
            file.as_ptr(),
            ptr::null(),
            ptr::null(),
            SW_SHOWNORMAL,
        )
    };

    if (result as isize) <= 32 {
        return Err(format!(
            "Failed to open target (ShellExecuteW code: {result:?})"
        ));
    }

    Ok(())
}
