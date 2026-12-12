$ErrorActionPreference = "Stop"
Set-Location -Path $PSScriptRoot

Write-Host "[1/2] Building optimized Rust CyberVPN release binary..." -ForegroundColor Cyan
cargo build --release

Write-Host "[2/2] Running Rust CyberVPN..." -ForegroundColor Green
cargo run --release
