use arboard::Clipboard;

pub fn copy_text(text: &str) -> Result<(), String> {
    let mut cb = Clipboard::new().map_err(|e| format!("Clipboard unavailable: {}", e))?;
    cb.set_text(text.to_string())
        .map_err(|e| format!("Clipboard write failed: {}", e))
}

#[cfg(target_os = "windows")]
pub fn paste_at_cursor(text: &str) -> Result<(), String> {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VK_CONTROL, VK_V,
    };

    copy_text(text)?;

    std::thread::sleep(std::time::Duration::from_millis(60));

    let make_key = |vk: u16, up: bool| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: if up { KEYEVENTF_KEYUP } else { 0 },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };

    let inputs = [
        make_key(VK_CONTROL, false),
        make_key(VK_V, false),
        make_key(VK_V, true),
        make_key(VK_CONTROL, true),
    ];

    let sent = unsafe { SendInput(inputs.len() as u32, inputs.as_ptr(), std::mem::size_of::<INPUT>() as i32) };
    if sent != inputs.len() as u32 {
        return Err("ADMIN_UIPI_BLOCKED".to_string());
    }
    Ok(())
}

#[cfg(not(target_os = "windows"))]
pub fn paste_at_cursor(text: &str) -> Result<(), String> {
    copy_text(text)
}
