use windows::{
    core::*,
    Win32::Foundation::*,
    Win32::System::LibraryLoader::GetModuleHandleW,
};

use super::constants::*;
use super::button::create_button;
use super::filter::create_filter_controls;
use super::listview::create_listview;
use super::statusbar::create_status_bar;

/// Creates all UI controls for the main window
pub unsafe fn create_controls(hwnd: HWND, listview: &mut HWND) -> Result<()> {
    let instance = GetModuleHandleW(None)?;

    // Toolbar buttons
    let y_pos = 10;
    let x_start = 10;
    let btn_width = 100;
    let btn_height = 30;
    let btn_spacing = 10;
    let mut x = x_start;

    create_button(instance, hwnd, "Connect", x, y_pos, btn_width, btn_height, IDC_BTN_CONNECT)?;
    x += btn_width + btn_spacing;

    create_button(instance, hwnd, "Disconnect", x, y_pos, btn_width, btn_height, IDC_BTN_DISCONNECT)?;
    x += btn_width + btn_spacing;

    create_button(instance, hwnd, "Pause", x, y_pos, btn_width, btn_height, IDC_BTN_PAUSE)?;
    x += btn_width + btn_spacing;

    create_button(instance, hwnd, "Clear", x, y_pos, btn_width, btn_height, IDC_BTN_CLEAR)?;
    x += btn_width + btn_spacing;

    create_button(instance, hwnd, "Export CSV", x, y_pos, btn_width, btn_height, IDC_BTN_EXPORT)?;
    x += btn_width + btn_spacing;

    create_button(instance, hwnd, "Kill Query", x, y_pos, btn_width, btn_height, IDC_BTN_KILL_QUERY)?;

    // Filter panel
    let filter_y = y_pos + btn_height + 15;
    create_filter_controls(instance, hwnd, filter_y)?;

    // ListView for queries
    let list_y = filter_y + 40;
    *listview = create_listview(instance, hwnd, list_y)?;

    // Status bar
    create_status_bar(instance, hwnd, list_y)?;

    Ok(())
}
