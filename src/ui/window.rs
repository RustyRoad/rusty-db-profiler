use std::sync::{Arc, Mutex};
use windows::{
    core::*,
    Win32::Foundation::*,
    Win32::Graphics::Gdi::*,
    Win32::System::LibraryLoader::GetModuleHandleW,
    Win32::UI::WindowsAndMessaging::*,
};
use tokio::sync::mpsc;

use crate::monitor::QueryMonitor;
use crate::db::QueryActivity;
use crate::filter::filter_queries;
use super::state::AppState;
use super::handlers::window_proc;
use super::controls::create_controls;
use super::constants::*;

pub struct MainWindow {
    hwnd: HWND,
    listview: HWND,
    state: Arc<Mutex<AppState>>,
    monitor: Option<Arc<QueryMonitor>>,
    runtime: Option<tokio::runtime::Runtime>,
    query_rx: Option<mpsc::UnboundedReceiver<Vec<QueryActivity>>>,
}

impl MainWindow {
    pub fn new() -> Result<Self> {
        unsafe {
            let instance = GetModuleHandleW(None)?;
            let window_class = w!("RustyDBProfilerClass");

            let wc = WNDCLASSW {
                lpfnWndProc: Some(window_proc),
                hInstance: instance.into(),
                lpszClassName: window_class,
                style: CS_HREDRAW | CS_VREDRAW,
                hCursor: LoadCursorW(None, IDC_ARROW)?,
                hbrBackground: HBRUSH((COLOR_WINDOW.0 + 1) as isize),
                ..Default::default()
            };

            RegisterClassW(&wc);

            let hwnd = CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                window_class,
                w!("PostgreSQL Query Profiler"),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                1400,
                800,
                None,
                None,
                instance,
                None,
            );

            if hwnd.0 == 0 {
                return Err(Error::from_win32());
            }

            ShowWindow(hwnd, SW_SHOW);
            if !UpdateWindow(hwnd).as_bool() {
                return Err(Error::from_win32());
            }

            Ok(Self {
                hwnd,
                listview: HWND::default(),
                state: Arc::new(Mutex::new(AppState::default())),
                monitor: None,
                runtime: None,
                query_rx: None,
            })
        }
    }

    pub fn set_monitor(&mut self, monitor: Arc<QueryMonitor>) {
        self.monitor = Some(monitor);
    }

    pub fn set_query_receiver(&mut self, rx: mpsc::UnboundedReceiver<Vec<QueryActivity>>) {
        self.query_rx = Some(rx);
    }

    pub fn set_runtime(&mut self, runtime: tokio::runtime::Runtime) {
        self.runtime = Some(runtime);
    }

    pub fn create_controls(&mut self) -> Result<()> {
        unsafe { 
            create_controls(self.hwnd, &mut self.listview)?;
            
            // Start a timer to update the UI every second
            SetTimer(self.hwnd, 1, 1000, None);
            
            Ok(())
        }
    }

    pub fn update_query_list(&mut self) {
        // Try to receive queries from the channel (non-blocking)
        let mut received_queries: Option<Vec<QueryActivity>> = None;
        
        if let Some(ref mut rx) = self.query_rx {
            if let Ok(queries) = rx.try_recv() {
                log::info!("Received {} queries from monitor", queries.len());
                
                // Store unfiltered queries in state
                if let Ok(mut state) = self.state.lock() {
                    state.queries = queries.clone();
                }
                
                // Update filter dropdowns with unique values
                unsafe {
                    self.populate_filter_dropdowns(&queries);
                }
                
                received_queries = Some(queries);
            }
        }
        
        // Now we can update UI without holding the borrow
        if let Some(queries) = received_queries {
            // Apply filters from state
            let filtered = if let Ok(state) = self.state.lock() {
                filter_queries(&queries, &state.filter)
            } else {
                queries.clone()
            };
            
            let total_count = queries.len();
            let filtered_count = filtered.len();
            
            // Update the ListView with filtered query data
            unsafe {
                self.populate_listview(&filtered);
                
                // Update status
                let status_text = if total_count == filtered_count {
                    format!("Status: Connected | Queries: {}", total_count)
                } else {
                    format!("Status: Connected | Queries: {} (filtered from {})", filtered_count, total_count)
                };
                self.update_status(&status_text);
            }
        }
    }
    
    unsafe fn populate_filter_dropdowns(&self, queries: &[QueryActivity]) {
        use windows::Win32::UI::WindowsAndMessaging::*;
        use std::collections::HashSet;
        
        let db_combo = GetDlgItem(self.hwnd, IDC_COMBO_DATABASE as i32);
        let user_combo = GetDlgItem(self.hwnd, IDC_COMBO_USER as i32);
        let ip_combo = GetDlgItem(self.hwnd, IDC_COMBO_CLIENT_IP as i32);
        
        // Get unique databases, users, and client IPs
        let databases: HashSet<String> = queries.iter().map(|q| q.datname.clone()).collect();
        let users: HashSet<String> = queries.iter().map(|q| q.usename.clone()).collect();
        let client_ips: HashSet<String> = queries.iter()
            .filter_map(|q| q.client_addr.clone())
            .filter(|ip| !ip.is_empty())
            .collect();
        
        // Populate database combo if empty
        if SendMessageW(db_combo, CB_GETCOUNT, WPARAM(0), LPARAM(0)).0 == 0 {
            // Add "All" option
            let all_text: Vec<u16> = "All\0".encode_utf16().collect();
            SendMessageW(db_combo, CB_ADDSTRING, WPARAM(0), LPARAM(all_text.as_ptr() as isize));
            SendMessageW(db_combo, CB_SETCURSEL, WPARAM(0), LPARAM(0));
            
            let mut db_vec: Vec<_> = databases.into_iter().collect();
            db_vec.sort();
            for db in db_vec {
                let text: Vec<u16> = format!("{}\0", db).encode_utf16().collect();
                SendMessageW(db_combo, CB_ADDSTRING, WPARAM(0), LPARAM(text.as_ptr() as isize));
            }
        }
        
        // Populate user combo if empty
        if SendMessageW(user_combo, CB_GETCOUNT, WPARAM(0), LPARAM(0)).0 == 0 {
            let all_text: Vec<u16> = "All\0".encode_utf16().collect();
            SendMessageW(user_combo, CB_ADDSTRING, WPARAM(0), LPARAM(all_text.as_ptr() as isize));
            SendMessageW(user_combo, CB_SETCURSEL, WPARAM(0), LPARAM(0));
            
            let mut user_vec: Vec<_> = users.into_iter().collect();
            user_vec.sort();
            for user in user_vec {
                let text: Vec<u16> = format!("{}\0", user).encode_utf16().collect();
                SendMessageW(user_combo, CB_ADDSTRING, WPARAM(0), LPARAM(text.as_ptr() as isize));
            }
        }
        
        // Populate client IP combo if empty
        if SendMessageW(ip_combo, CB_GETCOUNT, WPARAM(0), LPARAM(0)).0 == 0 {
            let all_text: Vec<u16> = "All\0".encode_utf16().collect();
            SendMessageW(ip_combo, CB_ADDSTRING, WPARAM(0), LPARAM(all_text.as_ptr() as isize));
            SendMessageW(ip_combo, CB_SETCURSEL, WPARAM(0), LPARAM(0));
            
            let mut ip_vec: Vec<_> = client_ips.into_iter().collect();
            ip_vec.sort();
            for ip in ip_vec {
                let text: Vec<u16> = format!("{}\0", ip).encode_utf16().collect();
                SendMessageW(ip_combo, CB_ADDSTRING, WPARAM(0), LPARAM(text.as_ptr() as isize));
            }
        }
    }
    
    pub fn apply_current_filters(&mut self) {
        use windows::Win32::UI::Controls::*;
        
        unsafe {
            let db_combo = GetDlgItem(self.hwnd, IDC_COMBO_DATABASE as i32);
            let user_combo = GetDlgItem(self.hwnd, IDC_COMBO_USER as i32);
            let ip_combo = GetDlgItem(self.hwnd, IDC_COMBO_CLIENT_IP as i32);
            
            let db_sel = SendMessageW(db_combo, CB_GETCURSEL, WPARAM(0), LPARAM(0)).0 as i32;
            let user_sel = SendMessageW(user_combo, CB_GETCURSEL, WPARAM(0), LPARAM(0)).0 as i32;
            let ip_sel = SendMessageW(ip_combo, CB_GETCURSEL, WPARAM(0), LPARAM(0)).0 as i32;
            
            let database_filter = if db_sel > 0 {
                let len = SendMessageW(db_combo, CB_GETLBTEXTLEN, WPARAM(db_sel as usize), LPARAM(0)).0;
                if len > 0 {
                    let mut buffer: Vec<u16> = vec![0; (len + 1) as usize];
                    SendMessageW(db_combo, CB_GETLBTEXT, WPARAM(db_sel as usize), LPARAM(buffer.as_mut_ptr() as isize));
                    Some(String::from_utf16_lossy(&buffer[..len as usize]))
                } else {
                    None
                }
            } else {
                None
            };
            
            let user_filter = if user_sel > 0 {
                let len = SendMessageW(user_combo, CB_GETLBTEXTLEN, WPARAM(user_sel as usize), LPARAM(0)).0;
                if len > 0 {
                    let mut buffer: Vec<u16> = vec![0; (len + 1) as usize];
                    SendMessageW(user_combo, CB_GETLBTEXT, WPARAM(user_sel as usize), LPARAM(buffer.as_mut_ptr() as isize));
                    Some(String::from_utf16_lossy(&buffer[..len as usize]))
                } else {
                    None
                }
            } else {
                None
            };
            
            let client_ip_filter = if ip_sel > 0 {
                let len = SendMessageW(ip_combo, CB_GETLBTEXTLEN, WPARAM(ip_sel as usize), LPARAM(0)).0;
                if len > 0 {
                    let mut buffer: Vec<u16> = vec![0; (len + 1) as usize];
                    SendMessageW(ip_combo, CB_GETLBTEXT, WPARAM(ip_sel as usize), LPARAM(buffer.as_mut_ptr() as isize));
                    Some(String::from_utf16_lossy(&buffer[..len as usize]))
                } else {
                    None
                }
            } else {
                None
            };
            
            // Update filter in state
            if let Ok(mut state) = self.state.lock() {
                state.filter.database = database_filter;
                state.filter.username = user_filter;
                state.filter.client_ip = client_ip_filter;
            }
            
            // Reapply filter to existing queries
            if let Ok(state) = self.state.lock() {
                let queries = state.queries.clone();
                let filtered = filter_queries(&queries, &state.filter);
                
                let total_count = queries.len();
                let filtered_count = filtered.len();
                
                // Clear and repopulate with filtered results
                SendMessageW(self.listview, LVM_DELETEALLITEMS, WPARAM(0), LPARAM(0));
                self.populate_listview(&filtered);
                
                let status_text = if total_count == filtered_count {
                    format!("Status: Connected | Queries: {}", total_count)
                } else {
                    format!("Status: Connected | Queries: {} (filtered from {})", filtered_count, total_count)
                };
                self.update_status(&status_text);
            }
        }
    }

    unsafe fn populate_listview(&self, queries: &[QueryActivity]) {
        use windows::Win32::UI::Controls::*;
        
        log::info!("populate_listview called with {} queries, listview handle: {:?}", queries.len(), self.listview);
        
        if self.listview.0 == 0 {
            log::error!("ListView handle is null!");
            return;
        }
        
        // Don't clear - let queries accumulate
        // Get current item count to append new items
        let current_count = SendMessageW(self.listview, LVM_GETITEMCOUNT, WPARAM(0), LPARAM(0)).0 as i32;
        
        // Add each query as a new row
        for (idx, query) in queries.iter().enumerate() {
            log::debug!("Adding query {} with PID {}", idx, query.pid);
            
            let item_index = current_count + idx as i32;
            
            // Insert item (PID column)
            let pid_str = format!("{}\0", query.pid);
            let mut pid_wide: Vec<u16> = pid_str.encode_utf16().collect();
            
            let lvi = LVITEMW {
                mask: LVIF_TEXT,
                iItem: item_index,
                iSubItem: 0,
                pszText: PWSTR(pid_wide.as_mut_ptr()),
                ..Default::default()
            };
            
            SendMessageW(
                self.listview,
                LVM_INSERTITEMW,
                WPARAM(0),
                LPARAM(&lvi as *const _ as isize),
            );
            
            // Set subitems (Database, User, State, Client IP, Start Time, Duration, Query Hash, Query)
            self.set_list_subitem(item_index, 1, &query.datname);
            self.set_list_subitem(item_index, 2, &query.usename);
            self.set_list_subitem(item_index, 3, &query.state);
            self.set_list_subitem(item_index, 4, &query.client_addr.clone().unwrap_or_default());
            let start_time = query.query_start
                .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string())
                .unwrap_or_else(|| "N/A".to_string());
            self.set_list_subitem(item_index, 5, &start_time);
            self.set_list_subitem(item_index, 6, &format!("{:.2}", query.duration_ms));
            self.set_list_subitem(item_index, 7, &query.query_hash[..8].to_string()); // First 8 chars of hash
            self.set_list_subitem(item_index, 8, &query.query[..query.query.len().min(100)].to_string()); // Truncate query
        }
    }

    unsafe fn set_list_subitem(&self, item: i32, subitem: i32, text: &str) {
        use windows::Win32::UI::Controls::*;
        
        let text_str = format!("{}\0", text);
        let mut text_wide: Vec<u16> = text_str.encode_utf16().collect();
        
        let lvi = LVITEMW {
            mask: LVIF_TEXT,
            iItem: item,
            iSubItem: subitem,
            pszText: PWSTR(text_wide.as_mut_ptr()),
            ..Default::default()
        };
        
        SendMessageW(
            self.listview,
            LVM_SETITEMTEXTW,
            WPARAM(item as usize),
            LPARAM(&lvi as *const _ as isize),
        );
    }

    fn update_status(&self, text: &str) {
        use super::constants::IDC_STATIC_STATUS;
        
        unsafe {
            let status_hwnd = GetDlgItem(self.hwnd, IDC_STATIC_STATUS as i32);
            let text_wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
            SetWindowTextW(status_hwnd, PCWSTR(text_wide.as_ptr()));
        }
    }

    pub fn run_message_loop(&mut self) -> Result<()> {
        unsafe {
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                // Handle filter update messages
                if msg.message == WM_USER_UPDATE_FILTER {
                    self.apply_current_filters();
                }
                
                // Check for new queries on each message loop iteration
                self.update_query_list();
                
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            Ok(())
        }
    }
}
