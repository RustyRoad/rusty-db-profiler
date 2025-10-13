use windows::Win32::UI::WindowsAndMessaging::WM_USER;

// Window messages
pub const WM_USER_UPDATE_QUERIES: u32 = WM_USER + 1;
pub const WM_USER_CONNECTION_STATUS: u32 = WM_USER + 2;
pub const WM_USER_UPDATE_FILTER: u32 = WM_USER + 3;

// Control IDs
pub const IDC_LISTVIEW: isize = 1001;
pub const IDC_BTN_CONNECT: isize = 1002;
pub const IDC_BTN_DISCONNECT: isize = 1003;
pub const IDC_BTN_PAUSE: isize = 1004;
pub const IDC_BTN_CLEAR: isize = 1005;
pub const IDC_BTN_EXPORT: isize = 1006;
#[allow(dead_code)]
pub const IDC_BTN_SETTINGS: isize = 1007;
pub const IDC_BTN_KILL_QUERY: isize = 1008;
pub const IDC_COMBO_DATABASE: isize = 1009;
pub const IDC_COMBO_USER: isize = 1010;
pub const IDC_EDIT_SEARCH: isize = 1011;
pub const IDC_STATIC_STATUS: isize = 1012;
pub const IDC_COMBO_CLIENT_IP: isize = 1013;
