use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use sysinfo::{ProcessesToUpdate, System};

const CHECK_INTERVAL: Duration = Duration::from_secs(1);
const STEAM_LAUNCH_TIMEOUT: Duration = Duration::from_secs(15);
const RIOT_LAUNCH_TIMEOUT: Duration = Duration::from_secs(35);
const EPIC_LAUNCH_TIMEOUT: Duration = Duration::from_secs(90);

const RIOT_PLATFORM: &str = "riot";
const STEAM_PLATFORM: &str = "steam";
const EPIC_PLATFORM: &str = "epic";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameSession {
    pub app_id: u32,

    #[serde(default)]
    pub game_id: String,

    #[serde(default = "default_steam_platform")]
    pub platform: String,

    pub game_name: String,
    pub started_at: u64,
    pub ended_at: Option<u64>,
    pub duration_seconds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveSession {
    pub app_id: u32,

    #[serde(default)]
    pub game_id: String,

    #[serde(default = "default_steam_platform")]
    pub platform: String,

    pub game_name: String,
    pub started_at: Option<u64>,
    pub detected: bool,
    pub elapsed_seconds: u64,

    #[serde(skip)]
    launch_requested_at: u64,
}

struct SessionState {
    enabled: bool,
    active: Option<ActiveSession>,
    history: Vec<GameSession>,
}

#[derive(Clone)]
pub struct SessionManager {
    state: Arc<Mutex<SessionState>>,
    history_path: PathBuf,
}

fn default_steam_platform() -> String {
    STEAM_PLATFORM.to_string()
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn save_history(state: &SessionState, path: &PathBuf) {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }

    if let Ok(json) = serde_json::to_string_pretty(&state.history) {
        let _ = fs::write(path, json);
    }
}

fn process_name_matches(system: &System, names: &[String]) -> bool {
    system.processes().values().any(|process| {
        let process_name = process.name().to_string_lossy();

        names
            .iter()
            .any(|name| process_name.eq_ignore_ascii_case(name))
    })
}

impl SessionManager {
    pub fn new(history_path: PathBuf) -> Self {
        let history = if history_path.exists() {
            fs::read_to_string(&history_path)
                .ok()
                .and_then(|content| serde_json::from_str(&content).ok())
                .unwrap_or_default()
        } else {
            Vec::new()
        };

        Self {
            state: Arc::new(Mutex::new(SessionState {
                enabled: true,
                active: None,
                history,
            })),
            history_path,
        }
    }

    pub fn set_enabled(&self, enabled: bool) -> Result<(), String> {
        let mut state = self.state.lock().map_err(|e| e.to_string())?;

        if state.enabled == enabled {
            return Ok(());
        }

        state.enabled = enabled;

        if !enabled {
            if let Some(active) = state.active.take() {
                if let Some(started_at) = active.started_at {
                    let ended_at = now();

                    let session = GameSession {
                        app_id: active.app_id,
                        game_id: active.game_id,
                        platform: active.platform,
                        game_name: active.game_name,
                        started_at,
                        ended_at: Some(ended_at),
                        duration_seconds: ended_at.saturating_sub(started_at),
                    };

                    state.history.insert(0, session);
                    state.history.truncate(500);

                    save_history(&state, &self.history_path);
                }
            }
        }

        Ok(())
    }

    // Steam session tracking

    pub fn start(
        &self,
        app_id: u32,
        game_name: String,
        game_dir: PathBuf,
    ) -> Result<(), String> {
        let game_dir = game_dir
            .canonicalize()
            .map_err(|e| format!("Failed to resolve game directory: {e}"))?;

        if !game_dir.is_dir() {
            return Err("Game installation directory does not exist".into());
        }

        let launch_requested_at = now();

        {
            let mut state = self.state.lock().map_err(|e| e.to_string())?;

            if !state.enabled {
                return Ok(());
            }

            if state.active.is_some() {
                return Err("A game session is already active".into());
            }

            state.active = Some(ActiveSession {
                app_id,
                game_id: app_id.to_string(),
                platform: STEAM_PLATFORM.to_string(),
                game_name,
                started_at: None,
                detected: false,
                elapsed_seconds: 0,
                launch_requested_at,
            });
        }

        let state = Arc::clone(&self.state);
        let history_path = self.history_path.clone();

        thread::spawn(move || {
            monitor_steam_session(
                state,
                history_path,
                app_id,
                launch_requested_at,
                game_dir,
            );
        });

        Ok(())
    }

    // Riot session tracking

    pub fn riot_processes_running(&self, process_names: &[&str]) -> bool {
        let mut system = System::new();
        system.refresh_processes(ProcessesToUpdate::All, true);

        let names = process_names
            .iter()
            .map(|name| name.to_string())
            .collect::<Vec<_>>();

        process_name_matches(&system, &names)
    }

    pub fn start_riot(
        &self,
        game_id: String,
        game_name: String,
        process_names: Vec<String>,
    ) -> Result<(), String> {
        if process_names.is_empty() {
            return Err("No process names were provided for Riot session tracking".into());
        }

        let launch_requested_at = now();

        {
            let mut state = self.state.lock().map_err(|e| e.to_string())?;

            if !state.enabled {
                return Ok(());
            }

            if state.active.is_some() {
                return Err("A game session is already active".into());
            }

            state.active = Some(ActiveSession {
                app_id: 0,
                game_id: game_id.clone(),
                platform: RIOT_PLATFORM.to_string(),
                game_name,
                started_at: None,
                detected: false,
                elapsed_seconds: 0,
                launch_requested_at,
            });
        }

        let state = Arc::clone(&self.state);
        let history_path = self.history_path.clone();

        thread::spawn(move || {
            monitor_riot_session(
                state,
                history_path,
                game_id,
                launch_requested_at,
                process_names,
            );
        });

        Ok(())
    }

    // Epic session tracking

    pub fn start_epic(
        &self,
        game_id: String,
        game_name: String,
        game_dir: PathBuf,
    ) -> Result<(), String> {
        let game_dir = game_dir
            .canonicalize()
            .map_err(|e| format!("Failed to resolve game directory: {e}"))?;

        if !game_dir.is_dir() {
            return Err("Game installation directory does not exist".into());
        }

        let launch_requested_at = now();

        {
            let mut state = self.state.lock().map_err(|e| e.to_string())?;

            if !state.enabled {
                return Ok(());
            }

            if state.active.is_some() {
                return Err("A game session is already active".into());
            }

            state.active = Some(ActiveSession {
                app_id: 0,
                game_id: game_id.clone(),
                platform: EPIC_PLATFORM.to_string(),
                game_name,
                started_at: None,
                detected: false,
                elapsed_seconds: 0,
                launch_requested_at,
            });
        }

        let state = Arc::clone(&self.state);
        let history_path = self.history_path.clone();

        thread::spawn(move || {
            monitor_epic_session(
                state,
                history_path,
                game_id,
                launch_requested_at,
                game_dir,
            );
        });

        Ok(())
    }

    pub fn get_active(&self) -> Result<Option<ActiveSession>, String> {
        let state = self.state.lock().map_err(|e| e.to_string())?;

        if !state.enabled {
            return Ok(None);
        }

        Ok(state.active.clone().map(|mut session| {
            if let Some(started_at) = session.started_at {
                session.elapsed_seconds = now().saturating_sub(started_at);
            }

            session
        }))
    }

    pub fn get_history(&self) -> Result<Vec<GameSession>, String> {
        let state = self.state.lock().map_err(|e| e.to_string())?;
        Ok(state.history.clone())
    }
}

fn monitor_steam_session(
    state: Arc<Mutex<SessionState>>,
    history_path: PathBuf,
    app_id: u32,
    launch_requested_at: u64,
    game_dir: PathBuf,
) {
    let mut system = System::new();
    let launch_deadline = std::time::Instant::now() + STEAM_LAUNCH_TIMEOUT;
    let mut detected_at: Option<u64> = None;

    loop {
        {
            let Ok(state) = state.lock() else {
                return;
            };

            if !state.enabled
                || !state.active.as_ref().is_some_and(|session| {
                    session.platform == STEAM_PLATFORM
                        && session.app_id == app_id
                        && session.launch_requested_at == launch_requested_at
                })
            {
                return;
            }
        }

        system.refresh_processes(ProcessesToUpdate::All, true);

        let game_running = system.processes().values().any(|process| {
            let Some(exe) = process.exe() else {
                return false;
            };

            let Ok(exe_path) = exe.canonicalize() else {
                return false;
            };

            exe_path.starts_with(&game_dir)
        });

        if game_running && detected_at.is_none() {
            detected_at = Some(now());
        }

        if detected_at.is_none()
            && std::time::Instant::now() >= launch_deadline
        {
            clear_pending_session(
                &state,
                STEAM_PLATFORM,
                &app_id.to_string(),
                launch_requested_at,
            );
            return;
        }

        if let Some(actual_start) = detected_at {
            if !game_running {
                finish_session(
                    &state,
                    &history_path,
                    STEAM_PLATFORM,
                    &app_id.to_string(),
                    launch_requested_at,
                    actual_start,
                );
                return;
            }
        }

        if !update_active_session(
            &state,
            STEAM_PLATFORM,
            &app_id.to_string(),
            launch_requested_at,
            detected_at,
        ) {
            return;
        }

        thread::sleep(CHECK_INTERVAL);
    }
}

fn monitor_epic_session(
    state: Arc<Mutex<SessionState>>,
    history_path: PathBuf,
    game_id: String,
    launch_requested_at: u64,
    game_dir: PathBuf,
) {
    let mut system = System::new();
    let launch_deadline = std::time::Instant::now() + EPIC_LAUNCH_TIMEOUT;
    let mut detected_at: Option<u64> = None;

    loop {
        {
            let Ok(state) = state.lock() else {
                return;
            };

            if !state.enabled
                || !state.active.as_ref().is_some_and(|session| {
                    session.platform == EPIC_PLATFORM
                        && session.game_id == game_id
                        && session.launch_requested_at == launch_requested_at
                })
            {
                return;
            }
        }

        system.refresh_processes(ProcessesToUpdate::All, true);

        let game_running = system.processes().values().any(|process| {
            let Some(exe) = process.exe() else {
                return false;
            };

            let Ok(exe_path) = exe.canonicalize() else {
                return false;
            };

            exe_path.starts_with(&game_dir)
        });

        if game_running && detected_at.is_none() {
            detected_at = Some(now());
        }

        if detected_at.is_none()
            && std::time::Instant::now() >= launch_deadline
        {
            clear_pending_session(
                &state,
                EPIC_PLATFORM,
                &game_id,
                launch_requested_at,
            );
            return;
        }

        if let Some(actual_start) = detected_at {
            if !game_running {
                finish_session(
                    &state,
                    &history_path,
                    EPIC_PLATFORM,
                    &game_id,
                    launch_requested_at,
                    actual_start,
                );
                return;
            }
        }

        if !update_active_session(
            &state,
            EPIC_PLATFORM,
            &game_id,
            launch_requested_at,
            detected_at,
        ) {
            return;
        }

        thread::sleep(CHECK_INTERVAL);
    }
}

fn monitor_riot_session(
    state: Arc<Mutex<SessionState>>,
    history_path: PathBuf,
    game_id: String,
    launch_requested_at: u64,
    process_names: Vec<String>,
) {
    let mut system = System::new();
    let launch_deadline = std::time::Instant::now() + RIOT_LAUNCH_TIMEOUT;
    let mut detected_at: Option<u64> = None;

    loop {
        {
            let Ok(state) = state.lock() else {
                return;
            };

            if !state.enabled
                || !state.active.as_ref().is_some_and(|session| {
                    session.platform == RIOT_PLATFORM
                        && session.game_id == game_id
                        && session.launch_requested_at == launch_requested_at
                })
            {
                return;
            }
        }

        system.refresh_processes(ProcessesToUpdate::All, true);

        let game_running = process_name_matches(&system, &process_names);

        if game_running && detected_at.is_none() {
            detected_at = Some(now());
        }

        if detected_at.is_none()
            && std::time::Instant::now() >= launch_deadline
        {
            clear_pending_session(
                &state,
                RIOT_PLATFORM,
                &game_id,
                launch_requested_at,
            );
            return;
        }

        if let Some(actual_start) = detected_at {
            if !game_running {
                finish_session(
                    &state,
                    &history_path,
                    RIOT_PLATFORM,
                    &game_id,
                    launch_requested_at,
                    actual_start,
                );
                return;
            }
        }

        if !update_active_session(
            &state,
            RIOT_PLATFORM,
            &game_id,
            launch_requested_at,
            detected_at,
        ) {
            return;
        }

        thread::sleep(CHECK_INTERVAL);
    }
}

fn update_active_session(
    state: &Arc<Mutex<SessionState>>,
    platform: &str,
    game_id: &str,
    launch_requested_at: u64,
    detected_at: Option<u64>,
) -> bool {
    let Ok(mut state) = state.lock() else {
        return false;
    };

    if !state.enabled {
        return false;
    }

    let Some(active) = state.active.as_mut() else {
        return false;
    };

    if active.platform != platform
        || active.game_id != game_id
        || active.launch_requested_at != launch_requested_at
    {
        return false;
    }

    if let Some(actual_start) = detected_at {
        active.detected = true;
        active.started_at = Some(actual_start);
        active.elapsed_seconds = now().saturating_sub(actual_start);
    }

    true
}

fn clear_pending_session(
    state: &Arc<Mutex<SessionState>>,
    platform: &str,
    game_id: &str,
    launch_requested_at: u64,
) {
    if let Ok(mut state) = state.lock() {
        if state.active.as_ref().is_some_and(|active| {
            active.platform == platform
                && active.game_id == game_id
                && active.launch_requested_at == launch_requested_at
        }) {
            state.active = None;
        }
    }
}

fn finish_session(
    state: &Arc<Mutex<SessionState>>,
    history_path: &PathBuf,
    platform: &str,
    game_id: &str,
    launch_requested_at: u64,
    actual_start: u64,
) {
    let Ok(mut state) = state.lock() else {
        return;
    };

    let Some(active) = state.active.as_ref() else {
        return;
    };

    if active.platform != platform
        || active.game_id != game_id
        || active.launch_requested_at != launch_requested_at
    {
        return;
    }

    let ended_at = now();

    let session = GameSession {
        app_id: active.app_id,
        game_id: active.game_id.clone(),
        platform: active.platform.clone(),
        game_name: active.game_name.clone(),
        started_at: actual_start,
        ended_at: Some(ended_at),
        duration_seconds: ended_at.saturating_sub(actual_start),
    };

    state.history.insert(0, session);
    state.history.truncate(500);

    save_history(&state, history_path);

    state.active = None;
}