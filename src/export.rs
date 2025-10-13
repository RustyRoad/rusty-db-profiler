use anyhow::Result;
use chrono::Local;
use csv::Writer;
use std::fs::File;

use crate::db::QueryActivity;

pub struct ExportService;

impl ExportService {
    pub fn export_to_csv(queries: &[QueryActivity], path: &str) -> Result<()> {
        let mut wtr = Writer::from_writer(File::create(path)?);

        // Write headers
        wtr.write_record(&[
            "PID",
            "User",
            "Application",
            "Client IP",
            "Database",
            "State",
            "Query Start",
            "Duration (ms)",
            "Wait Event Type",
            "Wait Event",
            "Query Hash",
            "Query",
        ])?;

        // Write data
        for query in queries {
            wtr.write_record(&[
                query.pid.to_string(),
                query.usename.clone(),
                query.application_name.clone(),
                query.client_addr.clone().unwrap_or_default(),
                query.datname.clone(),
                query.state.clone(),
                query.query_start
                    .map(|dt| dt.with_timezone(&Local).to_rfc3339())
                    .unwrap_or_default(),
                format!("{:.2}", query.duration_ms),
                query.wait_event_type.clone().unwrap_or_default(),
                query.wait_event.clone().unwrap_or_default(),
                query.query_hash.clone(),
                query.query.clone(),
            ])?;
        }

        wtr.flush()?;
        Ok(())
    }

    pub fn export_to_json(queries: &[QueryActivity], path: &str) -> Result<()> {
        let json = serde_json::to_string_pretty(queries)?;
        std::fs::write(path, json)?;
        Ok(())
    }
}
