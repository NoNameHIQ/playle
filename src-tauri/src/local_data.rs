use crate::models::OwnedGame;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::iter::Peekable;
use std::path::{Path, PathBuf};
use std::str::Chars;
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

/// Difference between a SteamID64 and the account ID used in `userdata`.
const STEAM_ID64_BASE: u64 = 76_561_197_960_265_728;
/// "Steamworks Common Redistributables" is not a game.
const REDISTRIBUTABLES_APP_ID: u32 = 228_980;

fn default_true() -> bool {
    true
}

fn default_riot_region() -> String {
    "eun1".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayleConfig {
    pub steam_api_key: Option<String>,
    pub steam_id64: Option<String>,
    pub steam_install_path: Option<String>,

    #[serde(default)]
    pub riot_user_name: Option<String>,

    #[serde(default)]
    pub riot_tag_line: Option<String>,

    #[serde(default = "default_riot_region")]
    pub riot_region: String,

    #[serde(default)]
    pub fortnite_username: Option<String>,

    #[serde(default = "default_true")]
    pub experimental_tray: bool,

    #[serde(default = "default_true")]
    pub experimental_session_tracking: bool,
}

impl Default for PlayleConfig {
    fn default() -> Self {
        Self {
            steam_api_key: None,
            steam_id64: None,
            steam_install_path: None,

            riot_user_name: None,
            riot_tag_line: None,
            riot_region: default_riot_region(),
            fortnite_username: None,

            experimental_tray: true,
            experimental_session_tracking: true,
        }
    }
}

pub fn config_path() -> PathBuf {
    let dir = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("playle");
    let _ = std::fs::create_dir_all(&dir);
    dir.join("config.json")
}

pub fn load_config() -> PlayleConfig {
    let path = config_path();
    let Ok(content) = std::fs::read_to_string(&path) else {
        return PlayleConfig::default();
    };
    serde_json::from_str(&content).unwrap_or_else(|e| {
        // Keep a copy so the next save doesn't destroy the user's settings.
        eprintln!("invalid config, backing it up: {e}");
        let _ = std::fs::copy(&path, path.with_extension("json.bak"));
        PlayleConfig::default()
    })
}

pub fn save_config(cfg: &PlayleConfig) -> Result<(), String> {
    let path = config_path();
    let parent = path
        .parent()
        .ok_or_else(|| "Invalid config path".to_string())?;
    let tmp_path = parent.join("config.json.tmp");

    let json = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    std::fs::write(&tmp_path, json).map_err(|e| e.to_string())?;

    if let Err(rename_err) = std::fs::rename(&tmp_path, &path) {
        #[cfg(target_os = "windows")]
        {
            let _ = std::fs::remove_file(&path);
            std::fs::rename(&tmp_path, &path).map_err(|e| {
                let _ = std::fs::remove_file(&tmp_path);
                e.to_string()
            })?;
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = std::fs::remove_file(&tmp_path);
            return Err(rename_err.to_string());
        }
        #[cfg(target_os = "windows")]
        let _ = rename_err;
    }

    Ok(())
}

// ---------- Cache helpers ----------

#[derive(Clone, Copy, PartialEq, Eq)]
struct FileFingerprint {
    len: u64,
    modified: Option<SystemTime>,
}

impl FileFingerprint {
    fn from_path(path: &Path) -> Option<Self> {
        let meta = std::fs::metadata(path).ok()?;
        Some(Self {
            len: meta.len(),
            modified: meta.modified().ok(),
        })
    }
}

struct LibraryRootsCacheEntry {
    fingerprint: FileFingerprint,
    roots: Vec<PathBuf>,
}

struct PlaytimeCacheEntry {
    fingerprint: FileFingerprint,
    times: HashMap<u32, u32>,
}

static LIBRARY_ROOTS_CACHE: OnceLock<Mutex<HashMap<PathBuf, LibraryRootsCacheEntry>>> =
    OnceLock::new();
static PLAYTIME_CACHE: OnceLock<Mutex<HashMap<PathBuf, PlaytimeCacheEntry>>> = OnceLock::new();

fn library_roots_cache() -> &'static Mutex<HashMap<PathBuf, LibraryRootsCacheEntry>> {
    LIBRARY_ROOTS_CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn playtime_cache() -> &'static Mutex<HashMap<PathBuf, PlaytimeCacheEntry>> {
    PLAYTIME_CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

// ---------- VDF / ACF parsing ----------

enum Vdf {
    Text(String),
    Block(Vec<(String, Vdf)>),
}

impl Vdf {
    fn entries(&self) -> &[(String, Vdf)] {
        match self {
            Vdf::Block(e) => e,
            Vdf::Text(_) => &[],
        }
    }

    /// Steam's keys vary in capitalisation, so ignore ASCII case.
    fn get(&self, key: &str) -> Option<&Vdf> {
        self.entries()
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, v)| v)
    }

    fn text(&self, key: &str) -> Option<&str> {
        match self.get(key)? {
            Vdf::Text(s) => Some(s),
            Vdf::Block(_) => None,
        }
    }
}

enum Token {
    Text(String),
    Open,
    Close,
}

fn next_token(chars: &mut Peekable<Chars>) -> Option<Token> {
    loop {
        match chars.next()? {
            c if c.is_whitespace() || c == '\u{feff}' => {}
            '/' if chars.peek() == Some(&'/') => {
                while !matches!(chars.next(), Some('\n') | None) {}
            }
            '{' => return Some(Token::Open),
            '}' => return Some(Token::Close),
            '"' => {
                let mut s = String::new();
                while let Some(c) = chars.next() {
                    match c {
                        '"' => break,
                        '\\' => match chars.next() {
                            Some('n') => s.push('\n'),
                            Some('t') => s.push('\t'),
                            Some(e) => s.push(e),
                            None => break,
                        },
                        _ => s.push(c),
                    }
                }
                return Some(Token::Text(s));
            }
            first => {
                let mut s = String::from(first);
                while let Some(c) = chars.next_if(|c| !c.is_whitespace() && !"{}\"".contains(*c))
                {
                    s.push(c);
                }
                return Some(Token::Text(s));
            }
        }
    }
}

fn parse_block(chars: &mut Peekable<Chars>, depth: u8) -> Vdf {
    let mut entries = Vec::new();
    while let Some(Token::Text(key)) = next_token(chars) {
        match next_token(chars) {
            Some(Token::Text(value)) => entries.push((key, Vdf::Text(value))),
            // The depth limit guards against stack overflow on corrupt files.
            Some(Token::Open) if depth < 32 => {
                entries.push((key, parse_block(chars, depth + 1)));
            }
            _ => break,
        }
    }
    Vdf::Block(entries)
}

fn parse_vdf(content: &str) -> Vdf {
    parse_block(&mut content.chars().peekable(), 0)
}

fn read_vdf(path: &Path) -> Option<Vdf> {
    std::fs::read_to_string(path).ok().map(|c| parse_vdf(&c))
}

// ---------- Library ----------

fn library_paths(vdf: &Vdf) -> Vec<PathBuf> {
    let Some(folders) = vdf.get("libraryfolders") else {
        return Vec::new();
    };
    folders
        .entries()
        .iter()
        .filter(|(k, _)| k.parse::<u32>().is_ok())
        .filter_map(|(_, v)| match v {
            Vdf::Text(path) => Some(path.as_str()), // old format
            Vdf::Block(_) => v.text("path"),
        })
        .map(PathBuf::from)
        .collect()
}

fn normalize_root(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

/// Get all Steam library root paths (steamapps dirs), deduplicated and cached by libraryfolders.vdf fingerprint.
pub fn get_library_roots(steam_path: &Path) -> Vec<PathBuf> {
    let main = steam_path.join("steamapps");
    let vdf_path = main.join("libraryfolders.vdf");

    let mut roots = Vec::new();
    let mut seen = HashSet::new();

    let main_norm = normalize_root(&main);
    if seen.insert(main_norm.clone()) {
        roots.push(main_norm);
    }

    let Some(fp) = FileFingerprint::from_path(&vdf_path) else {
        return roots;
    };

    if let Ok(cache) = library_roots_cache().lock()
        && let Some(entry) = cache.get(&vdf_path)
        && entry.fingerprint == fp
    {
        return entry.roots.clone();
    }

    if let Some(vdf) = read_vdf(&vdf_path) {
        for p in library_paths(&vdf) {
            let candidate = p.join("steamapps");
            if !candidate.is_dir() {
                continue;
            }
            let norm = normalize_root(&candidate);
            if seen.insert(norm.clone()) {
                roots.push(norm);
            }
        }
    }

    if let Ok(mut cache) = library_roots_cache().lock() {
        cache.insert(
            vdf_path,
            LibraryRootsCacheEntry {
                fingerprint: fp,
                roots: roots.clone(),
            },
        );
    }

    roots
}

/// Find the installation directory of a specific Steam game.
pub fn get_installed_game_dir(steam_path: &Path, app_id: u32) -> Result<PathBuf, String> {
    let manifest_name = format!("appmanifest_{app_id}.acf");

    for root in get_library_roots(steam_path) {
        let manifest = root.join(&manifest_name);

        let Some(vdf) = read_vdf(&manifest) else {
            continue;
        };

        let Some(state) = vdf.get("AppState") else {
            continue;
        };

        let install_dir = state
            .text("installdir")
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| format!("Missing installdir for Steam app {app_id}"))?;

        let game_dir = root.join("common").join(install_dir);

        if game_dir.is_dir() {
            return Ok(normalize_root(&game_dir));
        }

        return Err(format!(
            "Game directory does not exist for Steam app {app_id}"
        ));
    }

    Err(format!(
        "Installed Steam manifest not found for app {app_id}"
    ))
}

/// Read appmanifest files to get installed app IDs + names (no API needed).
pub fn get_installed_apps(steam_path: &Path) -> Vec<(u32, String)> {
    let mut apps = Vec::new();
    let mut seen = HashSet::new();

    for root in get_library_roots(steam_path) {
        let Ok(entries) = std::fs::read_dir(&root) else {
            continue;
        };
        for entry in entries.flatten() {
            let file_name = entry.file_name();
            let Some(file_str) = file_name.to_str() else {
                continue;
            };
            if !(file_str.starts_with("appmanifest_") && file_str.ends_with(".acf")) {
                continue;
            }
            let Some(vdf) = read_vdf(&entry.path()) else {
                continue;
            };
            let Some(state) = vdf.get("AppState") else {
                continue;
            };
            let id = state.text("appid").and_then(|s| s.parse::<u32>().ok());
            if let (Some(id), Some(name)) = (id, state.text("name"))
                && id != REDISTRIBUTABLES_APP_ID
                && seen.insert(id)
            {
                apps.push((id, name.to_string()));
            }
        }
    }

    apps.sort_by(|a, b| a.1.to_lowercase().cmp(&b.1.to_lowercase()));
    apps
}

pub fn get_local_library(steam_path: &Path) -> Vec<OwnedGame> {
    get_installed_apps(steam_path)
        .into_iter()
        .map(|(app_id, name)| OwnedGame {
            app_id,
            name,
            playtime_minutes: 0,
            header_image: Some(format!(
                "https://cdn.cloudflare.steamstatic.com/steam/apps/{app_id}/header.jpg"
            )),
            last_played: None,
            installed: true,
        })
        .collect()
}

// ---------- Playtime ----------

fn playtimes(vdf: &Vdf) -> HashMap<u32, u32> {
    let apps = ["UserLocalConfigStore", "Software", "Valve", "Steam", "apps"]
        .iter()
        .try_fold(vdf, |node, key| node.get(key));
    apps.map(Vdf::entries)
        .unwrap_or_default()
        .iter()
        .filter_map(|(id, app)| {
            Some((
                id.parse().ok()?,
                app.text("Playtime")?.parse().ok()?,
            ))
        })
        .collect()
}

fn read_cached_playtimes(localconfig_path: &Path) -> Option<HashMap<u32, u32>> {
    let fp = FileFingerprint::from_path(localconfig_path)?;

    if let Ok(cache) = playtime_cache().lock()
        && let Some(entry) = cache.get(localconfig_path)
        && entry.fingerprint == fp
    {
        return Some(entry.times.clone());
    }

    let vdf = read_vdf(localconfig_path)?;
    let parsed = playtimes(&vdf);

    if let Ok(mut cache) = playtime_cache().lock() {
        cache.insert(
            localconfig_path.to_path_buf(),
            PlaytimeCacheEntry {
                fingerprint: fp,
                times: parsed.clone(),
            },
        );
    }

    Some(parsed)
}

/// Read localconfig.vdf to get playtime per app (no API key needed).
/// With a SteamID64, only that account is read. Otherwise the highest value wins.
pub fn get_local_playtime(steam_path: &Path, steam_id64: Option<&str>) -> HashMap<u32, u32> {
    let userdata = steam_path.join("userdata");
    let account = steam_id64
        .and_then(|s| s.trim().parse::<u64>().ok())
        .and_then(|id| id.checked_sub(STEAM_ID64_BASE));
    let dirs: Vec<PathBuf> = match account {
        Some(id) => vec![userdata.join(id.to_string())],
        None => std::fs::read_dir(&userdata)
            .map(|d| d.flatten().map(|e| e.path()).collect())
            .unwrap_or_default(),
    };
    let mut result = HashMap::new();
    for dir in dirs {
        let localconfig = dir.join("config").join("localconfig.vdf");
        if let Some(times) = read_cached_playtimes(&localconfig) {
            for (id, minutes) in times {
                let best = result.entry(id).or_insert(0);
                *best = minutes.max(*best);
            }
        }
    }
    result
}

/// Merge local and API data without losing good local values.
pub fn merge_libraries(local: Vec<OwnedGame>, api: Vec<OwnedGame>) -> Vec<OwnedGame> {
    let mut map: HashMap<u32, OwnedGame> =
        local.into_iter().map(|g| (g.app_id, g)).collect();

    for mut g in api {
        if let Some(old) = map.remove(&g.app_id) {
            if g.name.is_empty() {
                g.name = old.name;
            }

            g.playtime_minutes = g.playtime_minutes.max(old.playtime_minutes);
            g.last_played = g.last_played.max(old.last_played);
            g.header_image = g.header_image.or(old.header_image);
            g.installed = g.installed || old.installed;
        }

        map.insert(g.app_id, g);
    }

    let mut games: Vec<_> = map.into_values().collect();

    games.sort_by(|a, b| {
        b.playtime_minutes
            .cmp(&a.playtime_minutes)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    games
}