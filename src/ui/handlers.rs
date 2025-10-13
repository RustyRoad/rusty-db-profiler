use windows::{
    core::*,
    Win32::Foundation::*,
    Win32::UI::Controls::*,
    Win32::UI::WindowsAndMessaging::*,
};

use super::constants::*;

// Helper macro to extract the low-order word from a DWORD
#[inline]
fn loword(l: u32) -> u16 {
    (l & 0xffff) as u16
}

#[inline]
fn hiword(l: u32) -> u16 {
    ((l >> 16) & 0xffff) as u16
}

pub unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        WM_COMMAND => {
            let ctrl_id = loword(wparam.0 as u32) as isize;
            let notify_code = hiword(wparam.0 as u32);
            handle_command(hwnd, ctrl_id, notify_code);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

pub unsafe fn handle_command(hwnd: HWND, ctrl_id: isize, notify_code: u16) {
    // Handle combo box selection changes
    if notify_code == CBN_SELCHANGE as u16 {
        if ctrl_id == IDC_COMBO_DATABASE {
            handle_database_filter_change(hwnd);
            return;
        } else if ctrl_id == IDC_COMBO_USER {
            handle_user_filter_change(hwnd);
            return;
        } else if ctrl_id == IDC_COMBO_CLIENT_IP {
            handle_client_ip_filter_change(hwnd);
            return;
        }
    }
    
    match ctrl_id {
        IDC_BTN_CONNECT => {
            MessageBoxW(
                hwnd,
                w!("Already connected!\n\nThe application auto-connects on startup using rustyroad.toml configuration.\n\nConnection details:\n- Database: spotlessbinco_dev\n- Host: 192.168.50.70:5432\n- Polling: Every 1 second"),
                w!("Connection Status"),
                MB_OK | MB_ICONINFORMATION,
            );
        }
        IDC_BTN_DISCONNECT => {
            MessageBoxW(
                hwnd, 
                w!("Disconnect functionality requires restart.\n\nThe application auto-connects on startup.\nTo disconnect, close the application."), 
                w!("Disconnect"), 
                MB_OK | MB_ICONINFORMATION
            );
        }
        IDC_BTN_CLEAR => {
            let listview = GetDlgItem(hwnd, IDC_LISTVIEW as i32);
            SendMessageW(listview, LVM_DELETEALLITEMS, WPARAM(0), LPARAM(0));
            MessageBoxW(
                hwnd,
                w!("ListView cleared.\n\nNote: This only clears the display.\nThe monitor will continue fetching queries."),
                w!("Clear"),
                MB_OK | MB_ICONINFORMATION,
            );
        }
        IDC_BTN_PAUSE => {
            MessageBoxW(
                hwnd,
                w!("Pause/Resume not yet fully implemented.\nUse monitor integration."),
                w!("Pause"),
                MB_OK | MB_ICONINFORMATION,
            );
        }
        IDC_BTN_KILL_QUERY => {
            MessageBoxW(
                hwnd,
                w!("Kill Query functionality requires selection.\nSelect a query PID from the list."),
                w!("Kill Query"),
                MB_OK | MB_ICONINFORMATION,
            );
        }
        IDC_BTN_EXPORT => {
            MessageBoxW(
                hwnd,
                w!("Export functionality - specify a file path in code.\nExample: queries.csv"),
                w!("Export"),
                MB_OK | MB_ICONINFORMATION,
            );
        }
        _ => {}
    }
}

unsafe fn handle_database_filter_change(hwnd: HWND) {
    let combo = GetDlgItem(hwnd, IDC_COMBO_DATABASE as i32);
    let sel = SendMessageW(combo, CB_GETCURSEL, WPARAM(0), LPARAM(0)).0 as i32;
    
    if sel >= 0 {
        // Get the selected text
        let len = SendMessageW(combo, CB_GETLBTEXTLEN, WPARAM(sel as usize), LPARAM(0)).0;
        if len > 0 {
            let mut buffer: Vec<u16> = vec![0; (len + 1) as usize];
            SendMessageW(combo, CB_GETLBTEXT, WPARAM(sel as usize), LPARAM(buffer.as_mut_ptr() as isize));
            let database = String::from_utf16_lossy(&buffer[..len as usize]);
            
            log::info!("Database filter changed to: {}", database);
            
            // Post a message to trigger UI update with the new filter
            PostMessageW(hwnd, WM_USER_UPDATE_FILTER, WPARAM(0), LPARAM(0)).ok();
        }
    }
}

unsafe fn handle_user_filter_change(hwnd: HWND) {
    let combo = GetDlgItem(hwnd, IDC_COMBO_USER as i32);
    let sel = SendMessageW(combo, CB_GETCURSEL, WPARAM(0), LPARAM(0)).0 as i32;
    
    if sel >= 0 {
        let len = SendMessageW(combo, CB_GETLBTEXTLEN, WPARAM(sel as usize), LPARAM(0)).0;
        if len > 0 {
            let mut buffer: Vec<u16> = vec![0; (len + 1) as usize];
            SendMessageW(combo, CB_GETLBTEXT, WPARAM(sel as usize), LPARAM(buffer.as_mut_ptr() as isize));
            let username = String::from_utf16_lossy(&buffer[..len as usize]);
            
            log::info!("User filter changed to: {}", username);
            
            PostMessageW(hwnd, WM_USER_UPDATE_FILTER, WPARAM(0), LPARAM(0)).ok();
        }
    }
}

unsafe fn handle_client_ip_filter_change(hwnd: HWND) {
    let combo = GetDlgItem(hwnd, IDC_COMBO_CLIENT_IP as i32);
    let sel = SendMessageW(combo, CB_GETCURSEL, WPARAM(0), LPARAM(0)).0 as i32;
    
    if sel >= 0 {
        let len = SendMessageW(combo, CB_GETLBTEXTLEN, WPARAM(sel as usize), LPARAM(0)).0;
        if len > 0 {
            let mut buffer: Vec<u16> = vec![0; (len + 1) as usize];
            SendMessageW(combo, CB_GETLBTEXT, WPARAM(sel as usize), LPARAM(buffer.as_mut_ptr() as isize));
            let client_ip = String::from_utf16_lossy(&buffer[..len as usize]);
            
            log::info!("Client IP filter changed to: {}", client_ip);
            
            PostMessageW(hwnd, WM_USER_UPDATE_FILTER, WPARAM(0), LPARAM(0)).ok();
        }
    }
}
