use anyhow::Result;
use std::collections::VecDeque;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{RwLock, mpsc};

use crate::config::RustyRoadConfig;
use crate::db::{DatabaseConnection, QueryActivity};

/// Query monitor that polls PostgreSQL and maintains a buffer of queries
pub struct QueryMonitor {
    connection: Arc<RwLock<DatabaseConnection>>,
    config: RustyRoadConfig,
    query_buffer: Arc<RwLock<VecDeque<QueryEvent>>>,
    is_paused: Arc<RwLock<bool>>,
    poll_interval_ms: u64,
    update_tx: mpsc::UnboundedSender<Vec<QueryActivity>>,
}

#[derive(Debug, Clone)]
pub struct QueryEvent {
    pub activity: QueryActivity,
    pub captured_at: chrono::DateTime<chrono::Utc>,
}

impl QueryMonitor {
    /// Create a new query monitor with an update channel
    pub fn new(
        connection: DatabaseConnection,
        config: RustyRoadConfig,
        poll_interval_ms: u64,
    ) -> (Self, mpsc::UnboundedReceiver<Vec<QueryActivity>>) {
        let (tx, rx) = mpsc::unbounded_channel();
        
        let monitor = Self {
            connection: Arc::new(RwLock::new(connection)),
            config,
            query_buffer: Arc::new(RwLock::new(VecDeque::with_capacity(10000))),
            is_paused: Arc::new(RwLock::new(false)),
            poll_interval_ms,
            update_tx: tx,
        };
        
        (monitor, rx)
    }

    /// Get the query buffer for reading
    pub fn get_buffer(&self) -> Arc<RwLock<VecDeque<QueryEvent>>> {
        Arc::clone(&self.query_buffer)
    }

    /// Get pause state
    pub fn get_pause_state(&self) -> Arc<RwLock<bool>> {
        Arc::clone(&self.is_paused)
    }

    /// Get connection reference
    pub fn get_connection(&self) -> Arc<RwLock<DatabaseConnection>> {
        Arc::clone(&self.connection)
    }

    /// Start the monitoring loop with auto-reconnect
    pub async fn start_polling(self: Arc<Self>) -> Result<()> {
        let mut interval = tokio::time::interval(Duration::from_millis(self.poll_interval_ms));
        let mut reconnect_attempts = 0u32;
        let max_reconnect_delay = Duration::from_secs(60);

        log::info!(
            "Starting query monitor for database: {}",
            self.config.database.database_name
        );

        loop {
            interval.tick().await;

            // Check if paused
            let is_paused = *self.is_paused.read().await;
            if is_paused {
                continue;
            }

            // Fetch queries
            match self.fetch_and_buffer_queries().await {
                Ok(count) => {
                    reconnect_attempts = 0; // Reset on success
                    if count > 0 {
                        log::debug!("Fetched {} active queries", count);
                    }
                }
                Err(e) => {
                    log::error!("Failed to fetch queries: {}", e);

                    // Auto-reconnect with exponential backoff
                    reconnect_attempts += 1;
                    let delay = std::cmp::min(
                        Duration::from_secs(2u64.pow(reconnect_attempts.min(5))),
                        max_reconnect_delay,
                    );

                    log::warn!(
                        "Attempting reconnect in {:?} (attempt {})",
                        delay,
                        reconnect_attempts
                    );

                    tokio::time::sleep(delay).await;

                    match self.reconnect().await {
                        Ok(_) => {
                            log::info!("Successfully reconnected to database");
                            reconnect_attempts = 0;
                        }
                        Err(e) => {
                            log::error!("Reconnection failed: {}", e);
                        }
                    }
                }
            }
        }
    }

    /// Fetch queries and add to buffer
    async fn fetch_and_buffer_queries(&self) -> Result<usize> {
        let connection = self.connection.read().await;
        let queries = connection.fetch_active_queries().await?;
        let count = queries.len();

        if count > 0 {
            log::info!("Fetched {} active queries from database", count);
            for (idx, q) in queries.iter().enumerate() {
                log::debug!("Query {}: PID={}, User={}, State={}, Query={}", 
                    idx, q.pid, q.usename, q.state, 
                    q.query.chars().take(50).collect::<String>());
            }
        }

        // Send update to UI via channel (non-blocking)
        let _ = self.update_tx.send(queries.clone());

        // Add to buffer with 10k limit
        let mut buffer = self.query_buffer.write().await;
        for query in queries {
            if buffer.len() >= 10000 {
                buffer.pop_front();
            }

            buffer.push_back(QueryEvent {
                activity: query,
                captured_at: chrono::Utc::now(),
            });
        }

        Ok(count)
    }

    /// Attempt to reconnect to database
    async fn reconnect(&self) -> Result<()> {
        let mut connection = self.connection.write().await;
        connection.reconnect().await
    }

    /// Toggle pause state
    pub async fn toggle_pause(&self) -> bool {
        let mut paused = self.is_paused.write().await;
        *paused = !*paused;
        let new_state = *paused;
        
        if new_state {
            log::info!("Query monitoring paused");
        } else {
            log::info!("Query monitoring resumed");
        }
        
        new_state
    }

    /// Clear the query buffer
    pub async fn clear_buffer(&self) {
        let mut buffer = self.query_buffer.write().await;
        buffer.clear();
        log::info!("Query buffer cleared");
    }

    /// Get current buffer statistics
    pub async fn get_stats(&self) -> BufferStats {
        let buffer = self.query_buffer.read().await;
        let is_paused = *self.is_paused.read().await;

        BufferStats {
            total_queries: buffer.len(),
            is_paused,
            database_name: self.config.database.database_name.clone(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct BufferStats {
    pub total_queries: usize,
    pub is_paused: bool,
    pub database_name: String,
}
