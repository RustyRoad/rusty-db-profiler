# Quick Start Guide

## Step 1: Create Configuration

Create `rustyroad.toml` in the project root:

```toml
[rustyroad_project]
name = "My PostgreSQL Project"

[database]
database_name = "spotlessbinco_dev"
database_user = "postgres"
database_password = "spike2"
database_host = "192.168.50.70"
database_port = "5432"
database_type = "postgresql"
```

## Step 2: Build the Application

```bash
# Development build (faster compile, slower runtime)
cargo build

# Production build (slower compile, faster runtime)
cargo build --release
```

## Step 3: Run

```bash
# Run in development mode
cargo run

# Or run the release binary
./target/release/rusty-db-profiler.exe
```

## Step 4: Using the Interface

### Main Window

The application automatically:
1. Loads `rustyroad.toml`
2. Connects to PostgreSQL
3. Starts monitoring queries every 1 second
4. Displays results in real-time grid

### Button Functions

- **Pause/Resume**: Stop/start query polling
- **Clear**: Remove all queries from display
- **Export CSV**: Save queries to CSV file
- **Kill Query**: Terminate selected query (select from grid first)

### Filtering

- **Database Dropdown**: Filter by specific database
- **User Dropdown**: Filter by specific user
- **Search Box**: Search query text

## Step 5: Monitoring Queries

### What You'll See

| Column | Description |
|--------|-------------|
| PID | Process ID of the connection |
| User | Database user executing the query |
| Database | Target database name |
| Client IP | Source IP address |
| Duration (ms) | How long the query has been running |
| State | `active`, `idle`, `idle in transaction` |
| Start Time | When the query began |
| Query Hash | MD5 hash for deduplication |
| Query | The SQL statement (truncated in display) |

### Color Coding (Future)

- 🟢 Green: Normal queries (<1s)
- 🟡 Yellow: Moderate queries (1-5s)
- 🔴 Red: Slow queries (>5s)

## Common Tasks

### Kill a Long-Running Query

1. Find the query in the grid
2. Click to select it
3. Click "Kill Query" button
4. Confirm the action

### Export Query History

1. Queries are automatically buffered (last 10,000)
2. Click "Export CSV" button
3. Choose file location
4. Data includes all captured fields

### Monitor Specific Database

1. Use the Database dropdown filter
2. Select the target database
3. Grid updates to show only that database

### Search for Specific Queries

1. Type keywords in the Search box
2. Searches query text and application name
3. Results filter in real-time

## Advanced Configuration

### Adjust Poll Interval

Edit `src/main.rs`:

```rust
let monitor = Arc::new(QueryMonitor::new(
    db_connection,
    rustyroad_config.clone(),
    2000, // Change from 1000 to 2000 for 2-second polling
));
```

### Change Buffer Size

Edit `src/monitor.rs`:

```rust
if buffer.len() >= 20000 { // Change from 10000
    buffer.pop_front();
}
```

### Modify Query Filters

Edit `src/db.rs` in the `fetch_active_queries()` method:

```sql
WHERE state != 'idle' 
  AND pid != pg_backend_pid()
  AND datname IS NOT NULL
  AND duration_ms > 100  -- Only show queries running >100ms
```

## Troubleshooting

### Connection Fails

Check PostgreSQL is running:
```bash
psql -h 192.168.50.70 -p 5432 -U postgres -l
```

### Permission Denied

Ensure user has access to `pg_stat_activity`:
```sql
GRANT pg_monitor TO postgres;
```

### No Queries Showing

Verify queries are actually running:
```sql
SELECT * FROM pg_stat_activity 
WHERE state != 'idle';
```

## Tips

1. **Keep it Running**: Leave the monitor open to build query history
2. **Pause When Needed**: Use Pause button when analyzing specific queries
3. **Export Regularly**: Save interesting patterns for later analysis
4. **Watch for Patterns**: Look for frequently repeated query hashes
5. **Monitor Duration**: High duration_ms indicates optimization opportunities

## Next Steps

- Monitor production database (create separate `rustyroad.toml`)
- Set up alerting for slow queries (future feature)
- Analyze query patterns over time
- Identify missing indexes from slow queries
- Track connection pool behavior

## Support

For issues or questions:
- Check the main README.md
- Review PostgreSQL logs
- Verify network connectivity
- Test with `psql` command-line tool
