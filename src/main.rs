mod db;
mod config;
mod export;
mod filter;
mod monitor; 
mod ui;

use anyhow::Result;
use log::info;
use std::sync::Arc;

use config::RustyRoadConfig;
use db::DatabaseConnection;
use monitor::QueryMonitor;
use crate::ui::window::MainWindow;

fn main() -> Result<()> {
    // Initialize logging
    env_logger::Builder::from_default_env()
        .filter_level(log::LevelFilter::Info)
        .init();

    info!("Starting PostgreSQL Query Profiler - RustyRoad Edition");

    // Load RustyRoad configuration
    let rustyroad_config = match RustyRoadConfig::load() {
        Ok(config) => {
            info!("Loaded configuration from rustyroad.toml");
            info!("Project: {}", config.rustyroad_project.name);
            info!("Database: {}", config.database.database_name);
            info!("Host: {}:{}", config.database.database_host, config.database.database_port);
            config
        }
        Err(e) => {
            eprintln!("Failed to load rustyroad.toml: {}", e);
            eprintln!("\nPlease create a rustyroad.toml file with the following format:");
            eprintln!("\n[rustyroad_project]");
            eprintln!("name = \"My Project\"");
            eprintln!("\n[database]");
            eprintln!("database_name = \"spotlessbinco_dev\"");
            eprintln!("database_user = \"postgres\"");
            eprintln!("database_password = \"spike2\"");
            eprintln!("database_host = \"192.168.50.70\"");
            eprintln!("database_port = \"5432\"");
            eprintln!("database_type = \"postgresql\"\n");
            std::process::exit(1);
        }
    };

    // Create connection profile from RustyRoad config
    let connection_profile = rustyroad_config.to_connection_profile();
    let mut db_connection = DatabaseConnection::new(connection_profile.clone());

    // Connect to database using Tokio runtime
    let rt = tokio::runtime::Runtime::new()?;
    rt.block_on(async {
        info!("Connecting to PostgreSQL...");
        match db_connection.connect().await {
            Ok(_) => {
                info!("Successfully connected to database: {}", rustyroad_config.database.database_name);
            }
            Err(e) => {
                eprintln!("Failed to connect to database: {}", e);
                eprintln!("Please verify your rustyroad.toml configuration");
                std::process::exit(1);
            }
        }
    });

    // Create query monitor with 1-second polling interval
    let (monitor, query_rx) = QueryMonitor::new(
        db_connection,
        rustyroad_config.clone(),
        1000, // 1 second polling
    );
    let monitor = Arc::new(monitor);

    // Start monitoring in background
    let monitor_clone = Arc::clone(&monitor);
    rt.spawn(async move {
        if let Err(e) = monitor_clone.start_polling().await {
            log::error!("Query monitor stopped: {}", e);
        }
    });

    info!("Query monitoring started");

    // Create and show main window
    let mut window = MainWindow::new()?;
    window.set_monitor(monitor);
    window.set_query_receiver(query_rx);
    window.set_runtime(rt);
    window.create_controls()?;

    info!("UI initialized, starting message loop");

    // Run message loop
    window.run_message_loop()?;

    Ok(())
}
