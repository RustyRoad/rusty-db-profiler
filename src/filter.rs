use crate::db::QueryActivity;

#[derive(Debug, Clone, Default)]
pub struct QueryFilter {
    pub database: Option<String>,
    pub username: Option<String>,
    pub client_ip: Option<String>,
    pub min_duration_ms: f64,
    pub search_text: String,
}

impl QueryFilter {
    pub fn matches(&self, query: &QueryActivity) -> bool {
        // Filter by database
        if let Some(ref db) = self.database {
            if !db.is_empty() && query.datname != *db {
                return false;
            }
        }

        // Filter by username
        if let Some(ref user) = self.username {
            if !user.is_empty() && query.usename != *user {
                return false;
            }
        }

        // Filter by client IP
        if let Some(ref ip) = self.client_ip {
            if !ip.is_empty() {
                let empty_string = String::new();
                let query_ip = query.client_addr.as_ref().unwrap_or(&empty_string);
                if query_ip != ip {
                    return false;
                }
            }
        }

        // Filter by duration
        if query.duration_ms < self.min_duration_ms {
            return false;
        }

        // Filter by search text
        if !self.search_text.is_empty() {
            let search_lower = self.search_text.to_lowercase();
            if !query.query.to_lowercase().contains(&search_lower)
                && !query.application_name.to_lowercase().contains(&search_lower)
            {
                return false;
            }
        }

        true
    }
}

pub fn filter_queries(queries: &[QueryActivity], filter: &QueryFilter) -> Vec<QueryActivity> {
    queries
        .iter()
        .filter(|q| filter.matches(q))
        .cloned()
        .collect()
}
