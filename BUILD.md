# Build and Deployment Guide

## Prerequisites

### Required Software

1. **Rust Toolchain** (1.70.0 or later)
   ```bash
   # Install via rustup
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   
   # On Windows, download from: https://rustup.rs/
   ```

2. **PostgreSQL Client Libraries** (for tokio-postgres)
   - Windows: Included in PostgreSQL installation
   - Linux: `sudo apt-get install libpq-dev`
   - macOS: `brew install postgresql`

3. **Windows SDK** (Windows only, for Win32 APIs)
   - Installed with Visual Studio or Build Tools for Visual Studio
   - Minimum: Windows 10 SDK

### Optional Tools

- `cargo-watch` - For development hot-reloading
  ```bash
  cargo install cargo-watch
  ```

- `cargo-release` - For version management
  ```bash
  cargo install cargo-release
  ```

## Development Build

### Debug Build (Fast Compile, Slow Runtime)

```bash
# Standard debug build
cargo build

# Run without building first
cargo run

# Watch for changes and rebuild
cargo watch -x run
```

Debug builds include:
- Debug symbols
- No optimizations
- Stack trace information
- Larger binary size (~50MB)

### Testing Connection

Before building, test your configuration:

```bash
# Create test config
cat > rustyroad.toml << EOF
[rustyroad_project]
name = "Test Project"

[database]
database_name = "postgres"
database_user = "postgres"
database_password = "your_password"
database_host = "localhost"
database_port = "5432"
database_type = "postgresql"
EOF

# Run and check logs
RUST_LOG=info cargo run
```

## Production Build

### Release Build (Slow Compile, Fast Runtime)

```bash
# Standard release build
cargo build --release

# Output location
ls -lh target/release/rusty-db-profiler.exe
```

### Optimized Release Build

The `Cargo.toml` already includes optimizations:

```toml
[profile.release]
opt-level = "z"        # Optimize for size
lto = true             # Link-time optimization
codegen-units = 1      # Better optimization, slower compile
strip = true           # Remove debug symbols
```

Build with these settings:
```bash
cargo build --release
```

Expected binary size: ~5-10MB (Windows)

### Build Statistics

```bash
# Show compile time and binary size
time cargo build --release
du -h target/release/rusty-db-profiler.exe
```

## Cross-Platform Builds

### Windows (from Windows)

```bash
# Native build
cargo build --release --target x86_64-pc-windows-msvc

# Output
target/x86_64-pc-windows-msvc/release/rusty-db-profiler.exe
```

### Windows (from Linux/macOS)

```bash
# Install cross-compilation toolchain
rustup target add x86_64-pc-windows-gnu

# Install MinGW
# Ubuntu: sudo apt-get install mingw-w64
# macOS: brew install mingw-w64

# Build
cargo build --release --target x86_64-pc-windows-gnu
```

### Linux (from Windows with WSL)

```bash
# From WSL
rustup target add x86_64-unknown-linux-gnu
cargo build --release --target x86_64-unknown-linux-gnu
```

## Deployment Packages

### Standalone Deployment (Windows)

Create a deployment package with all necessary files:

```bash
# Build release
cargo build --release

# Create deployment directory
mkdir -p deploy/rusty-db-profiler

# Copy executable
cp target/release/rusty-db-profiler.exe deploy/rusty-db-profiler/

# Copy configuration template
cp rustyroad.toml.example deploy/rusty-db-profiler/rustyroad.toml

# Copy documentation
cp README.md QUICKSTART.md deploy/rusty-db-profiler/

# Create distribution archive
cd deploy
zip -r rusty-db-profiler-v0.1.0-windows.zip rusty-db-profiler/
```

### Example rustyroad.toml.example

Create this template file:

```toml
# RustyRoad Configuration Template
# Copy this to rustyroad.toml and update with your settings

[rustyroad_project]
name = "Your Project Name"

[database]
database_name = "your_database"
database_user = "postgres"
database_password = "your_password"
database_host = "localhost"
database_port = "5432"
database_type = "postgresql"
```

### Deployment Structure

```
rusty-db-profiler/
├── rusty-db-profiler.exe
├── rustyroad.toml          # User creates from template
├── rustyroad.toml.example  # Template provided
├── README.md
└── QUICKSTART.md
```

## Installation Instructions

### For End Users

1. **Extract Archive**
   ```bash
   unzip rusty-db-profiler-v0.1.0-windows.zip
   cd rusty-db-profiler
   ```

2. **Configure Database**
   ```bash
   # Copy template
   cp rustyroad.toml.example rustyroad.toml
   
   # Edit with your settings
   notepad rustyroad.toml  # Windows
   ```

3. **Run Application**
   ```bash
   ./rusty-db-profiler.exe
   ```

### System Requirements

- **Operating System**: Windows 10 or later
- **Memory**: Minimum 50MB RAM, Recommended 100MB+
- **Disk Space**: 10MB for application
- **Network**: Access to PostgreSQL server (port 5432 default)

## Verification

### Test Deployment Package

```bash
# Extract to temp directory
mkdir test-deploy
cd test-deploy
unzip ../rusty-db-profiler-v0.1.0-windows.zip

# Create test config
cd rusty-db-profiler
cat > rustyroad.toml << EOF
[rustyroad_project]
name = "Test"

[database]
database_name = "postgres"
database_user = "postgres"
database_password = "test"
database_host = "localhost"
database_port = "5432"
database_type = "postgresql"
EOF

# Run
./rusty-db-profiler.exe
```

### Check Dependencies

```bash
# Windows: Check DLL dependencies
dumpbin /dependents target/release/rusty-db-profiler.exe

# Should only show system DLLs:
# - KERNEL32.dll
# - USER32.dll
# - WS2_32.dll (Windows Sockets)
# - etc.
```

## Continuous Integration

### GitHub Actions Example

Create `.github/workflows/build.yml`:

```yaml
name: Build

on:
  push:
    branches: [ main ]
  pull_request:
    branches: [ main ]

jobs:
  build:
    runs-on: windows-latest
    
    steps:
    - uses: actions/checkout@v3
    
    - name: Setup Rust
      uses: actions-rs/toolchain@v1
      with:
        toolchain: stable
        override: true
    
    - name: Build
      run: cargo build --release --verbose
    
    - name: Test
      run: cargo test --release --verbose
    
    - name: Upload Artifact
      uses: actions/upload-artifact@v3
      with:
        name: rusty-db-profiler-windows
        path: target/release/rusty-db-profiler.exe
```

## Version Management

### Update Version

Edit `Cargo.toml`:

```toml
[package]
name = "rusty-db-profiler"
version = "0.2.0"  # Increment version
edition = "2021"
```

### Create Release

```bash
# Tag version
git tag -a v0.2.0 -m "Version 0.2.0 - Added feature X"
git push origin v0.2.0

# Build release
cargo build --release

# Create distribution
./scripts/create-release.sh v0.2.0
```

## Troubleshooting Build Issues

### "linker not found"

```bash
# Windows: Install Visual Studio Build Tools
# Download from: https://visualstudio.microsoft.com/downloads/

# Or use GNU toolchain
rustup toolchain install stable-x86_64-pc-windows-gnu
rustup default stable-x86_64-pc-windows-gnu
```

### "failed to run custom build command for tokio-postgres"

```bash
# Install PostgreSQL client libraries
# Windows: Install PostgreSQL (includes libpq)
# Linux: sudo apt-get install libpq-dev postgresql-server-dev-all
```

### "windows-rs build failed"

```bash
# Install Windows SDK
# Download from: https://developer.microsoft.com/en-us/windows/downloads/windows-sdk/
```

### Large Binary Size

If binary is too large (>20MB):

```bash
# Use UPX compression
upx --best --lzma target/release/rusty-db-profiler.exe

# Alternative: Optimize Cargo.toml
# Already optimized with opt-level = "z" and strip = true
```

## Performance Optimization

### Compile-Time Optimization

Already configured in `Cargo.toml`:
- LTO (Link-Time Optimization)
- Minimal code units
- Size optimization
- Symbol stripping

### Runtime Optimization

To profile performance:

```bash
# Install profiling tools
cargo install flamegraph

# Run with profiling
cargo flamegraph -- ./target/release/rusty-db-profiler.exe

# Analyze flamegraph.svg
```

## Security Considerations

### Configuration File

The `rustyroad.toml` contains passwords:

1. **Never commit with real passwords**
   ```bash
   # Add to .gitignore
   echo "rustyroad.toml" >> .gitignore
   ```

2. **Use environment variables** (future enhancement)
   ```rust
   database_password = std::env::var("PGPASSWORD")
       .unwrap_or_else(|_| config.database.database_password.clone())
   ```

3. **Set file permissions**
   ```bash
   # Linux/macOS
   chmod 600 rustyroad.toml
   
   # Windows: Use Properties > Security > Advanced
   ```

## Distribution Checklist

Before releasing:

- [ ] Update version in `Cargo.toml`
- [ ] Run `cargo build --release`
- [ ] Test on clean Windows installation
- [ ] Verify all features work
- [ ] Check binary size (<15MB)
- [ ] Create release notes
- [ ] Package with README and QUICKSTART
- [ ] Include rustyroad.toml.example
- [ ] Create GitHub release with binaries
- [ ] Update documentation links

## Support

For build issues:
- Check Rust version: `rustc --version`
- Verify PostgreSQL client libraries installed
- Review build logs for specific errors
- Test connection with `psql` first
