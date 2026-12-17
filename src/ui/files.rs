#[cfg(windows)]
pub(super) fn select_application() -> Result<Option<std::path::PathBuf>, String> {
    select_file("Выбрать приложение", "Приложения (*.exe)\0*.exe\0\0")
}

#[cfg(windows)]
pub(super) fn select_file(title: &str, filter: &str) -> Result<Option<std::path::PathBuf>, String> {
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::UI::Controls::Dialogs::*;
    let filter: Vec<u16> = filter.encode_utf16().collect();
    let title: Vec<u16> = title.encode_utf16().chain(Some(0)).collect();
    let mut path = vec![0_u16; 32768];
    let mut dialog = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        lpstrFilter: filter.as_ptr(),
        lpstrTitle: title.as_ptr(),
        lpstrFile: path.as_mut_ptr(),
        nMaxFile: path.len() as u32,
        Flags: OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
        ..Default::default()
    };
    if unsafe { GetOpenFileNameW(&mut dialog) } != 0 {
        let end = path
            .iter()
            .position(|&unit| unit == 0)
            .unwrap_or(path.len());
        Ok(Some(std::ffi::OsString::from_wide(&path[..end]).into()))
    } else {
        let code = unsafe { CommDlgExtendedError() };
        if code == 0 {
            Ok(None)
        } else {
            Err(format!("Не удалось открыть окно выбора файла ({code:#x})."))
        }
    }
}
#[cfg(target_os = "macos")]
pub(super) fn select_file(_: &str, _: &str) -> Result<Option<std::path::PathBuf>, String> {
    let out = std::process::Command::new("/usr/bin/osascript")
        .args(["-e", "POSIX path of (choose file)"])
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Ok(None);
    }
    Ok(Some(std::path::PathBuf::from(
        String::from_utf8_lossy(&out.stdout).trim_end_matches('\n'),
    )))
}
