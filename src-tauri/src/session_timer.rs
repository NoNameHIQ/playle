
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use sysinfo::{ProcessesToUpdate, System};

const CHECK_INTERVAL: Duration = Duration::from_secs(2);
const LAUNCH_TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameSession {
    pub app_id: u32,
    pub game_name: String,
    pub started_at: u64,
    pub ended_at: Option<u64>,
    pub duration_seconds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveSession {
    pub app_id: u32,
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
                // Save only sessions whose game process was actually detected.
                if let Some(started_at) = active.started_at {
                    let ended_at = now();

                    let session = GameSession {
                        app_id: active.app_id,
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

        let started_at = now();

        {
            let mut state = self.state.lock().map_err(|e| e.to_string())?;

            // Tracking may have been disabled while the game was launching.
            if !state.enabled {
                return Ok(());
            }

            if state.active.is_some() {
                return Err("A game session is already active".into());
            }

            state.active = Some(ActiveSession {
                app_id,
                game_name,
                started_at: None,
                detected: false,
                elapsed_seconds: 0,
                launch_requested_at: started_at,
            });
        }

        let state = Arc::clone(&self.state);
        let history_path = self.history_path.clone();

        thread::spawn(move || {
            monitor_session(
                state,
                history_path,
                app_id,
                started_at,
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

fn monitor_session(
    state: Arc<Mutex<SessionState>>,
    history_path: PathBuf,
    app_id: u32,
    launch_requested_at: u64,
    game_dir: PathBuf,
) {
    let mut system = System::new();
    let launch_deadline = std::time::Instant::now() + LAUNCH_TIMEOUT;
    let mut detected_at: Option<u64> = None;

    loop {
        // Stop immediately after the active session is cleared or tracking disabled.
        {
            let Ok(state) = state.lock() else {
                return;
            };

            if !state.enabled
                || !state.active.as_ref().is_some_and(|s| {
                    s.app_id == app_id
                        && s.launch_requested_at == launch_requested_at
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
            if let Ok(mut state) = state.lock() {
                if state.active.as_ref().is_some_and(|s| {
                    s.app_id == app_id
                        && s.launch_requested_at == launch_requested_at
                }) {
                    state.active = None;
                }
            }

            return;
        }

        if let Some(actual_start) = detected_at {
            if !game_running {
                finish_session(
                    &state,
                    &history_path,
                    app_id,
                    launch_requested_at,
                    actual_start,
                );
                return;
            }
        }

        if let Ok(mut state) = state.lock() {
            if !state.enabled {
                return;
            }

            if let Some(active) = state.active.as_mut() {
                if active.app_id != app_id
                    || active.launch_requested_at != launch_requested_at
                {
                    return;
                }

                if let Some(actual_start) = detected_at {
                    active.detected = true;
                    active.started_at = Some(actual_start);
                    active.elapsed_seconds =
                        now().saturating_sub(actual_start);
                }
            } else {
                return;
            }
        } else {
            return;
        }

        thread::sleep(CHECK_INTERVAL);
    }
}

fn finish_session(
    state: &Arc<Mutex<SessionState>>,
    history_path: &PathBuf,
    app_id: u32,
    launch_requested_at: u64,
    actual_start: u64,
) {
    let Ok(mut state) = state.lock() else {
        return;
    };

    let Some(active) = state.active.as_ref() else {
        return;
    };

    if active.app_id != app_id
        || active.launch_requested_at != launch_requested_at
    {
        return;
    }

    let ended_at = now();

    let session = GameSession {
        app_id,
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
