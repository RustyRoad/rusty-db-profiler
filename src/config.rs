use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

use crate::db::ConnectionProfile;

// RustyRoad configuration structures
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RustyRoadConfig {
    pub rustyroad_project: ProjectConfig,
    pub database: DatabaseConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectConfig {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub database_name: String,
    pub database_user: String,
    pub database_password: String,
    pub database_host: String,
    pub database_port: String,
    pub database_type: String,
}

impl RustyRoadConfig {
    /// Load configuration from rustyroad.toml in current directory
    pub fn load() -> Result<Self> {
        let config_path = std::env::current_dir()?.join("rustyroad.toml");
        
        if !config_path.exists() {
            anyhow::bail!(
                "rustyroad.toml not found in current directory. Please create one with database configuration."
            );
        }

        let config_str = fs::read_to_string(&config_path)
            .context("Failed to read rustyroad.toml")?;
        
        let config: RustyRoadConfig = toml::from_str(&config_str)
            .context("Failed to parse rustyroad.toml")?;
        
        Ok(config)
    }

    /// Build PostgreSQL connection string from RustyRoad config
    #[allow(dead_code)]
    pub fn connection_string(&self) -> String {
        format!(
            "host={} port={} user={} password={} dbname={}",
            self.database.database_host,
            self.database.database_port,
            self.database.database_user,
            self.database.database_password,
            self.database.database_name
        )
    }

    /// Convert to ConnectionProfile for compatibility
    pub fn to_connection_profile(&self) -> ConnectionProfile {
        ConnectionProfile {
            name: self.rustyroad_project.name.clone(),
            host: self.database.database_host.clone(),
            port: self.database.database_port.parse().unwrap_or(5432),
            username: self.database.database_user.clone(),
            password: self.database.database_password.clone(),
            database: self.database.database_name.clone(),
            ssl_mode: crate::db::SslMode::Prefer,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct AppConfig {
    pub profiles: Vec<ConnectionProfile>,
    pub last_profile: Option<String>,
    pub poll_interval_ms: u64,
    pub slow_query_threshold_ms: f64,
    pub theme: Theme,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub enum Theme {
    Light,
    Dark,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            profiles: vec![ConnectionProfile::default()],
            last_profile: None,
            poll_interval_ms: 1000,
            slow_query_threshold_ms: 1000.0,
            theme: Theme::Light,
        }
    }
}

#[allow(dead_code)]
impl AppConfig {
    pub fn config_path() -> Result<PathBuf> {
        let mut path = dirs::config_dir()
            .context("Failed to get config directory")?;
        path.push("rusty-db-profiler");
        fs::create_dir_all(&path)?;
        path.push("config.json");
        Ok(path)
    }

    pub fn load() -> Result<Self> {
        let path = Self::config_path()?;
        
        if !path.exists() {
            let config = Self::default();
            config.save()?;
            return Ok(config);
        }

        let content = fs::read_to_string(&path)?;
        let config: Self = serde_json::from_str(&content)?;
        Ok(config)
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_path()?;
        let content = serde_json::to_string_pretty(self)?;
        fs::write(&path, content)?;
        Ok(())
    }

    pub fn add_profile(&mut self, profile: ConnectionProfile) {
        self.profiles.push(profile);
    }

    pub fn get_profile(&self, name: &str) -> Option<&ConnectionProfile> {
        self.profiles.iter().find(|p| p.name == name)
    }
}
