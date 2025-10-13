use windows::{
    core::*,
    Win32::Foundation::*,
    Win32::UI::WindowsAndMessaging::*,
};

use super::constants::*;

/// Creates a status bar at the bottom of the window
pub unsafe fn create_status_bar(instance: HMODULE, hwnd: HWND, list_y: i32) -> Result<()> {
    let status = CreateWindowExW(
        WINDOW_EX_STYLE::default(),
        w!("STATIC"),
        w!("Status: Disconnected"),
        WS_VISIBLE | WS_CHILD,
        10, list_y + 620, 1360, 20,
        hwnd,
        HMENU(IDC_STATIC_STATUS),
        instance,
        None,
    );
    if status.0 == 0 {
        return Err(Error::from_win32());
    }
    Ok(())
}
