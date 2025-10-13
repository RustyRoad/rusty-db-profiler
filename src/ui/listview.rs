use windows::{
    core::*,
    Win32::Foundation::*,
    Win32::UI::Controls::*,
    Win32::UI::WindowsAndMessaging::*,
};

use super::constants::*;

/// Creates the main ListView control for displaying query data
pub unsafe fn create_listview(instance: HMODULE, hwnd: HWND, list_y: i32) -> Result<HWND> {
    let listview = CreateWindowExW(
        WS_EX_CLIENTEDGE,
        w!("SysListView32"),
        w!(""),
        WS_VISIBLE | WS_CHILD | WINDOW_STYLE(LVS_REPORT as u32)
            | WINDOW_STYLE(LVS_SINGLESEL as u32) | WS_VSCROLL | WS_HSCROLL,
        10, list_y, 1360, 600,
        hwnd,
        HMENU(IDC_LISTVIEW),
        instance,
        None,
    );
    
    if listview.0 == 0 {
        return Err(Error::from_win32());
    }

    SendMessageW(
        listview,
        LVM_SETEXTENDEDLISTVIEWSTYLE,
        WPARAM(0),
        LPARAM((LVS_EX_FULLROWSELECT | LVS_EX_GRIDLINES) as isize),
    );

    add_listview_columns(listview)?;
    Ok(listview)
}

/// Adds columns to the ListView
unsafe fn add_listview_columns(listview: HWND) -> Result<()> {
    let columns = [
        ("PID", 80),
        ("Database", 100),
        ("User", 100),
        ("State", 80),
        ("Client IP", 120),
        ("Start Time", 150),
        ("Duration (ms)", 100),
        ("Query Hash", 100),
        ("Query", 500),
    ];

    for (i, (name, width)) in columns.iter().enumerate() {
        let mut text: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
        let lvc = LVCOLUMNW {
            mask: LVCF_TEXT | LVCF_WIDTH | LVCF_SUBITEM,
            cx: *width,
            pszText: PWSTR(text.as_mut_ptr()),
            iSubItem: i as i32,
            ..Default::default()
        };

        SendMessageW(
            listview,
            LVM_INSERTCOLUMNW,
            WPARAM(i),
            LPARAM(&lvc as *const _ as isize),
        );
    }

    Ok(())
}
