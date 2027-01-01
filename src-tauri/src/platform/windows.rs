use std::path::PathBuf;

/// Detects Steam installation on Windows without spawning console processes.
pub fn detect_steam_path() -> Option<PathBuf> {
    let candidates = [
        r"C:\Program Files (x86)\Steam",
        r"C:\Program Files\Steam",
        r"D:\Steam",
        r"E:\Steam",
    ]
    .map(PathBuf::from);

    if let Some(found) = candidates
        .iter()
        .find(|path| path.join("steamapps").exists())
    {
        return Some(found.clone());
    }

    registry_steam_path().filter(|path| path.join("steamapps").exists())
}

#[cfg(target_os = "windows")]
fn registry_steam_path() -> Option<PathBuf> {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use std::ptr;
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, KEY_READ, REG_VALUE_TYPE, RegCloseKey, RegOpenKeyExW,
        RegQueryValueExW,
    };

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    unsafe {
        let mut hkey: HKEY = ptr::null_mut();
        let subkey = to_wide(r"Software\Valve\Steam");

        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            KEY_READ,
            &mut hkey,
        ) != ERROR_SUCCESS
        {
            return None;
        }

        let value_name = to_wide("SteamPath");
        let mut value_type: REG_VALUE_TYPE = 0;
        let mut size: u32 = 0;

        let status = RegQueryValueExW(
            hkey,
            value_name.as_ptr(),
            ptr::null_mut(),
            &mut value_type,
            ptr::null_mut(),
            &mut size,
        );

        if status != ERROR_SUCCESS || size < 2 {
            RegCloseKey(hkey);
            return None;
        }

        let mut buf: Vec<u16> = vec![0; (size as usize).div_ceil(2)];
        let status = RegQueryValueExW(
            hkey,
            value_name.as_ptr(),
            ptr::null_mut(),
            &mut value_type,
            buf.as_mut_ptr() as *mut u8,
            &mut size,
        );

        RegCloseKey(hkey);

        if status != ERROR_SUCCESS {
            return None;
        }

        while buf.last() == Some(&0) {
            buf.pop();
        }

        let raw = OsString::from_wide(&buf).to_string_lossy().replace('/', "\\");
        Some(PathBuf::from(raw))
    }
}

#[cfg(not(target_os = "windows"))]
fn registry_steam_path() -> Option<PathBuf> {
    None
}

/// Launches a Steam game using its App ID without spawning `cmd.exe`.
#[cfg(target_os = "windows")]
pub fn launch_game(app_id: u32) -> Result<(), String> {
    use std::ptr;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let url = format!("steam://rungameid/{app_id}");
    let operation: Vec<u16> = "open".encode_utf16().chain(std::iter::once(0)).collect();
    let file: Vec<u16> = url.encode_utf16().chain(std::iter::once(0)).collect();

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
        return Err(format!("Failed to launch Steam game (ShellExecuteW code: {result:?})"));
    }

    Ok(())
}

#[cfg(not(target_os = "windows"))]
pub fn launch_game(app_id: u32) -> Result<(), String> {
    let url = format!("steam://rungameid/{app_id}");
    std::process::Command::new("xdg-open")
        .arg(&url)
        .spawn()
        .map_err(|error| format!("Failed to launch Steam game: {error}"))?;
    Ok(())
}