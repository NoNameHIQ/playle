use crate::models::OwnedGame;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::iter::Peekable;
use std::path::{Path, PathBuf};
use std::str::Chars;

/// Difference between a SteamID64 and the account ID used in `userdata`.
const STEAM_ID64_BASE: u64 = 76_561_197_960_265_728;
/// "Steamworks Common Redistributables" is not a game.
const REDISTRIBUTABLES_APP_ID: u32 = 228_980;


fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayleConfig {
    pub steam_api_key: Option<String>,
    pub steam_id64: Option<String>,
    pub steam_install_path: Option<String>,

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
    let json = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    std::fs::write(config_path(), json).map_err(|e| e.to_string())
}

/// Find the Steam install path: registry first, then common locations.
pub fn detect_steam_path() -> Option<PathBuf> {
    registry_steam_path()
        .into_iter()
        .chain(
            [
                r"C:\Program Files (x86)\Steam",
                r"C:\Program Files\Steam",
                r"D:\Steam",
                r"E:\Steam",
            ]
            .map(PathBuf::from),
        )
        .find(|p| p.join("steamapps").exists())
}

fn registry_steam_path() -> Option<PathBuf> {
    let mut cmd = std::process::Command::new("reg");
    cmd.args(["query", r"HKCU\Software\Valve\Steam", "/v", "SteamPath"]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let output = cmd.output().ok()?;
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .find(|l| l.contains("SteamPath"))
        .and_then(|l| l.split_once("REG_SZ"))
        .map(|(_, v)| v.trim())
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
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
            '/' if chars.peek() == Some(&'/') => while !matches!(chars.next(), Some('\n') | None) {},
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
                while let Some(c) = chars.next_if(|c| !c.is_whitespace() && !"{}\"".contains(*c)) {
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
            Some(Token::Open) if depth < 32 => entries.push((key, parse_block(chars, depth + 1))),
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

/// Get all Steam library root paths (steamapps dirs).
pub fn get_library_roots(steam_path: &Path) -> Vec<PathBuf> {
    let main = steam_path.join("steamapps");
    let mut roots = vec![main.clone()];
    if let Some(vdf) = read_vdf(&main.join("libraryfolders.vdf")) {
        roots.extend(
            library_paths(&vdf)
                .into_iter()
                .map(|p| p.join("steamapps"))
                .filter(|p| p.exists()),
        );
    }
    roots
}

/// Find the installation directory of a specific Steam game.
pub fn get_installed_game_dir(
    steam_path: &Path,
    app_id: u32,
) -> Result<PathBuf, String> {
    for root in get_library_roots(steam_path) {
        let manifest = root.join(format!("appmanifest_{}.acf", app_id));

        let Some(vdf) = read_vdf(&manifest) else {
            continue;
        };

        let Some(state) = vdf.get("AppState") else {
            continue;
        };

        let install_dir = state
            .text("installdir")
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| format!("Missing installdir for Steam app {}", app_id))?;

        let game_dir = root.join("common").join(install_dir);

        if game_dir.is_dir() {
            return game_dir
                .canonicalize()
                .map_err(|e| format!("Failed to resolve game directory: {e}"));
        }

        return Err(format!(
            "Game directory does not exist for Steam app {}",
            app_id
        ));
    }

    Err(format!(
        "Installed Steam manifest not found for app {}",
        app_id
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
            let file = entry.file_name().to_string_lossy().to_string();
            if !file.starts_with("appmanifest_") || !file.ends_with(".acf") {
                continue;
            }
            let Some(vdf) = read_vdf(&entry.path()) else {
                continue;
            };
            let Some(state) = vdf.get("AppState") else {
                continue;
            };
            let id = state.text("appid").and_then(|s| s.parse::<u32>().ok());
            if let (Some(id), Some(name)) = (id, state.text("name")) {
                if id != REDISTRIBUTABLES_APP_ID && seen.insert(id) {
                    apps.push((id, name.to_string()));
                }
            }
        }
    }
    apps.sort_by(|a, b| a.1.cmp(&b.1));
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
                "https://cdn.cloudflare.steamstatic.com/steam/apps/{}/header.jpg",
                app_id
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
        .filter_map(|(id, app)| Some((id.parse().ok()?, app.text("Playtime")?.parse().ok()?)))
        .collect()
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
        if let Some(vdf) = read_vdf(&dir.join("config").join("localconfig.vdf")) {
            for (id, minutes) in playtimes(&vdf) {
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
            .then_with(|| a.name.cmp(&b.name))
    });

    games
}


