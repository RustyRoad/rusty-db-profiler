use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use rustyroad::database::{Database, PoolConnection};
use serde::{Deserialize, Serialize};
use sqlx::Row;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionProfile {
    pub name: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    #[serde(skip_serializing)]
    pub password: String,
    pub database: String,
    pub ssl_mode: SslMode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SslMode {
    Disable,
    Prefer,
    Require,
}

impl Default for ConnectionProfile {
    fn default() -> Self {
        Self {
            name: "Default".to_string(),
            host: "192.168.50.70".to_string(),
            port: 5432,
            username: "postgres".to_string(),
            password: String::new(),
            database: "postgres".to_string(),
            ssl_mode: SslMode::Prefer,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryActivity {
    pub pid: i32,
    pub usename: String,
    pub application_name: String,
    pub client_addr: Option<String>,
    pub datname: String,
    pub state: String,
    pub query_start: Option<DateTime<Utc>>,
    pub state_change: Option<DateTime<Utc>>,
    pub wait_event_type: Option<String>,
    pub wait_event: Option<String>,
    pub duration_ms: f64,
    pub query: String,
    pub query_hash: String,
}

pub struct DatabaseConnection {
    pool: Option<PoolConnection>,
    profile: ConnectionProfile,
}

impl DatabaseConnection {
    pub fn new(profile: ConnectionProfile) -> Self {
        Self { 
            pool: None,
            profile 
        }
    }

    pub async fn connect(&mut self) -> Result<()> {
        // Create database config
        let database = Database::new(
            self.profile.database.clone(),
            self.profile.username.clone(),
            self.profile.password.clone(),
            self.profile.host.clone(),
            self.profile.port,
            "postgres",
        );

        // Get the connection pool
        self.pool = Some(Database::get_db_pool(database).await
            .map_err(|e| anyhow::anyhow!("Failed to connect to PostgreSQL: {}", e))?);

        log::info!("Connected to PostgreSQL at {}:{}", self.profile.host, self.profile.port);
        Ok(())
    }

    pub async fn reconnect(&mut self) -> Result<()> {
        log::warn!("Attempting to reconnect...");
        tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
        self.connect().await
    }

    pub fn is_connected(&self) -> bool {
        self.pool.is_some()
    }

    pub async fn fetch_active_queries(&self) -> Result<Vec<QueryActivity>> {
        let pool = self.pool.as_ref()
            .context("Not connected to database")?;

        let query = r#"
            SELECT 
                pid,
                COALESCE(usename, '') as usename,
                COALESCE(application_name, '') as application_name,
                host(client_addr) as client_addr,
                COALESCE(datname, '') as datname,
                COALESCE(state, '') as state,
                query_start,
                state_change,
                wait_event_type,
                wait_event,
                CAST((EXTRACT(EPOCH FROM (NOW() - query_start)) * 1000) AS DOUBLE PRECISION) AS duration_ms,
                COALESCE(query, '') as query,
                md5(COALESCE(query, '')) as query_hash
            FROM pg_stat_activity
            WHERE pid != pg_backend_pid()
              AND datname IS NOT NULL
            ORDER BY query_start DESC
            LIMIT 1000
        "#;

        let rows = match pool {
            PoolConnection::Pg(pool) => {
                sqlx::query(query).fetch_all(pool).await?
            }
            _ => return Err(anyhow::anyhow!("Only PostgreSQL is supported")),
        };
        
        let mut activities = Vec::new();
        for row in rows {
            let activity = QueryActivity {
                pid: row.try_get(0)?,
                usename: row.try_get(1)?,
                application_name: row.try_get(2)?,
                client_addr: row.try_get(3)?,
                datname: row.try_get(4)?,
                state: row.try_get(5)?,
                query_start: row.try_get::<Option<DateTime<Utc>>, _>(6)?,
                state_change: row.try_get(7)?,
                wait_event_type: row.try_get(8)?,
                wait_event: row.try_get(9)?,
                duration_ms: row.try_get(10)?,
                query: row.try_get(11)?,
                query_hash: row.try_get(12)?,
            };
            activities.push(activity);
        }

        Ok(activities)
    }

    pub async fn get_databases(&self) -> Result<Vec<String>> {
        let pool = self.pool.as_ref()
            .context("Not connected to database")?;

        let query = "SELECT datname FROM pg_database WHERE datistemplate = false ORDER BY datname";

        let rows = match pool {
            PoolConnection::Pg(pool) => {
                sqlx::query(query).fetch_all(pool).await?
            }
            _ => return Err(anyhow::anyhow!("Only PostgreSQL is supported")),
        };

        Ok(rows.iter().map(|row| row.try_get(0).unwrap()).collect())
    }

    pub async fn get_users(&self) -> Result<Vec<String>> {
        let pool = self.pool.as_ref()
            .context("Not connected to database")?;

        let query = "SELECT DISTINCT usename FROM pg_stat_activity WHERE usename IS NOT NULL ORDER BY usename";

        let rows = match pool {
            PoolConnection::Pg(pool) => {
                sqlx::query(query).fetch_all(pool).await?
            }
            _ => return Err(anyhow::anyhow!("Only PostgreSQL is supported")),
        };

        Ok(rows.iter().map(|row| row.try_get(0).unwrap()).collect())
    }

    /// Kill a running query by terminating its backend process
    pub async fn kill_query(&self, pid: i32) -> Result<()> {
        let pool = self.pool.as_ref()
            .context("Not connected to database")?;

        let query = "SELECT pg_terminate_backend($1)";

        match pool {
            PoolConnection::Pg(pool) => {
                sqlx::query(query)
                    .bind(pid)
                    .execute(pool)
                    .await
                    .context("Failed to terminate backend")?;
            }
            _ => return Err(anyhow::anyhow!("Only PostgreSQL is supported")),
        }

        log::info!("Terminated backend with PID: {}", pid);
        Ok(())
    }

    /// Get EXPLAIN plan for a query
    pub async fn explain_query(&self, query_text: &str) -> Result<String> {
        let pool = self.pool.as_ref()
            .context("Not connected to database")?;

        let explain_query = format!("EXPLAIN (FORMAT JSON, ANALYZE false) {}", query_text);
        
        let rows = match pool {
            PoolConnection::Pg(pool) => {
                sqlx::query(&explain_query).fetch_all(pool).await
                    .context("Failed to explain query")?
            }
            _ => return Err(anyhow::anyhow!("Only PostgreSQL is supported")),
        };

        if rows.is_empty() {
            return Ok("No execution plan available".to_string());
        }

        let plan: serde_json::Value = rows[0].try_get(0)?;
        Ok(serde_json::to_string_pretty(&plan)?)
    }
}
