use std::path::PathBuf;
use std::process::Command;

/// Detects Steam installation on Windows.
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
        .find(|path| path.join("steamapps").exists())
}

/// Reads Steam installation path from Windows Registry.
fn registry_steam_path() -> Option<PathBuf> {
    let output = Command::new("reg")
        .args([
            "query",
            r"HKCU\Software\Valve\Steam",
            "/v",
            "SteamPath",
        ])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let stdout = String::from_utf8_lossy(&output.stdout);

    stdout.lines().find_map(|line| {
        if line.contains("SteamPath") {
            line.split_whitespace()
                .last()
                .map(|value| PathBuf::from(value.replace('/', "\\")))
        } else {
            None
        }
    })
}

/// Launches a Steam game using its App ID.
pub fn launch_game(app_id: u32) -> Result<(), String> {
    let url = format!("steam://rungameid/{app_id}");

    Command::new("cmd")
        .args(["/C", "start", "", &url])
        .spawn()
        .map_err(|error| format!("Failed to launch Steam game: {error}"))?;

    Ok(())
}
