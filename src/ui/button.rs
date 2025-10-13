use windows::{
    core::*,
    Win32::Foundation::*,
    Win32::UI::WindowsAndMessaging::*,
};

/// Creates a button control with the specified parameters
pub unsafe fn create_button(
    instance: HMODULE,
    hwnd: HWND,
    text: &str,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    id: isize,
) -> Result<()> {
    let text_wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    let btn = CreateWindowExW(
        WINDOW_EX_STYLE::default(),
        w!("BUTTON"),
        PCWSTR(text_wide.as_ptr()),
        WS_VISIBLE | WS_CHILD | WINDOW_STYLE(BS_PUSHBUTTON as u32),
        x, y, width, height,
        hwnd,
        HMENU(id),
        instance,
        None,
    );
    if btn.0 == 0 {
        return Err(Error::from_win32());
    }
    Ok(())
}
