use crate::db::{ConnectionProfile, QueryActivity};
use crate::filter::QueryFilter;

#[derive(Debug)]
pub struct AppState {
    pub queries: Vec<QueryActivity>,
    pub filtered_queries: Vec<QueryActivity>,
    pub filter: QueryFilter,
    pub is_paused: bool,
    pub is_connected: bool,
    pub connection_profile: ConnectionProfile,
    pub selected_pid: Option<i32>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            queries: Vec::new(),
            filtered_queries: Vec::new(),
            filter: QueryFilter::default(),
            is_paused: false,
            is_connected: false,
            connection_profile: ConnectionProfile::default(),
            selected_pid: None,
        }
    }
}
