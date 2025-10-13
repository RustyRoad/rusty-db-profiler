use windows::{
    core::*,
    Win32::Foundation::*,
    Win32::UI::WindowsAndMessaging::*,
};

use super::constants::*;

/// Creates filter controls (database, user, and search)
pub unsafe fn create_filter_controls(instance: HMODULE, hwnd: HWND, filter_y: i32) -> Result<()> {
    let mut x = 10;

    // Database filter
    let db_label = CreateWindowExW(
        WINDOW_EX_STYLE::default(),
        w!("STATIC"),
        w!("Database:"),
        WS_VISIBLE | WS_CHILD,
        x, filter_y, 80, 20,
        hwnd, None, instance, None,
    );
    if db_label.0 == 0 {
        return Err(Error::from_win32());
    }

    let db_combo = CreateWindowExW(
        WINDOW_EX_STYLE::default(),
        w!("COMBOBOX"),
        w!(""),
        WS_VISIBLE | WS_CHILD | WINDOW_STYLE(CBS_DROPDOWNLIST as u32) | WS_VSCROLL,
        x + 85, filter_y - 3, 150, 200,
        hwnd, HMENU(IDC_COMBO_DATABASE), instance, None,
    );
    if db_combo.0 == 0 {
        return Err(Error::from_win32());
    }
    x += 250;

    // User filter
    let user_label = CreateWindowExW(
        WINDOW_EX_STYLE::default(),
        w!("STATIC"),
        w!("User:"),
        WS_VISIBLE | WS_CHILD,
        x, filter_y, 50, 20,
        hwnd, None, instance, None,
    );
    if user_label.0 == 0 {
        return Err(Error::from_win32());
    }

    let user_combo = CreateWindowExW(
        WINDOW_EX_STYLE::default(),
        w!("COMBOBOX"),
        w!(""),
        WS_VISIBLE | WS_CHILD | WINDOW_STYLE(CBS_DROPDOWNLIST as u32) | WS_VSCROLL,
        x + 55, filter_y - 3, 150, 200,
        hwnd, HMENU(IDC_COMBO_USER), instance, None,
    );
    if user_combo.0 == 0 {
        return Err(Error::from_win32());
    }
    x += 220;

    // Client IP filter
    let ip_label = CreateWindowExW(
        WINDOW_EX_STYLE::default(),
        w!("STATIC"),
        w!("Client IP:"),
        WS_VISIBLE | WS_CHILD,
        x, filter_y, 70, 20,
        hwnd, None, instance, None,
    );
    if ip_label.0 == 0 {
        return Err(Error::from_win32());
    }

    let ip_combo = CreateWindowExW(
        WINDOW_EX_STYLE::default(),
        w!("COMBOBOX"),
        w!(""),
        WS_VISIBLE | WS_CHILD | WINDOW_STYLE(CBS_DROPDOWNLIST as u32) | WS_VSCROLL,
        x + 75, filter_y - 3, 150, 200,
        hwnd, HMENU(IDC_COMBO_CLIENT_IP), instance, None,
    );
    if ip_combo.0 == 0 {
        return Err(Error::from_win32());
    }
    x += 240;

    // Search box
    let search_label = CreateWindowExW(
        WINDOW_EX_STYLE::default(),
        w!("STATIC"),
        w!("Search:"),
        WS_VISIBLE | WS_CHILD,
        x, filter_y, 60, 20,
        hwnd, None, instance, None,
    );
    if search_label.0 == 0 {
        return Err(Error::from_win32());
    }

    let search_edit = CreateWindowExW(
        WS_EX_CLIENTEDGE,
        w!("EDIT"),
        w!(""),
        WS_VISIBLE | WS_CHILD | WINDOW_STYLE(ES_LEFT as u32) | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
        x + 65, filter_y - 3, 250, 24,
        hwnd, HMENU(IDC_EDIT_SEARCH), instance, None,
    );
    if search_edit.0 == 0 {
        return Err(Error::from_win32());
    }

    Ok(())
}
