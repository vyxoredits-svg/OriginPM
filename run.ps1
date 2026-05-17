# OriginPM Compiler & REPL Tool Bootstrapper
#
# This script automates compiler building, unit testing, and REPL launching.

Clear-Host

Write-Host "==================================================" -ForegroundColor Cyan
Write-Host "         OriginPM Developer Tool Suite (±)        " -ForegroundColor Cyan
Write-Host "==================================================" -ForegroundColor Cyan
Write-Host ""

# 1. Detect if Cargo/Rust toolchain is installed
$CargoCheck = Get-Command cargo -ErrorAction SilentlyContinue

if (-not $CargoCheck) {
    Write-Host "[!] Rust Toolchain Missing" -ForegroundColor Yellow
    Write-Host "The Rust compiler toolchain is required to build the OriginPM compiler frontend, interpreter, and REPL." -ForegroundColor White
    Write-Host ""
    Write-Host "To install Rust, please visit: https://rustup.rs/" -ForegroundColor Green
    Write-Host "Or run the following command in an Administrator shell:" -ForegroundColor Gray
    Write-Host "  winget install Rustlang.Rustup" -ForegroundColor Cyan
    Write-Host ""
    Write-Host "Once installed, restart your terminal and execute run.ps1 again." -ForegroundColor White
    Write-Host "--------------------------------------------------" -ForegroundColor Gray
    Exit 1
}

# 2. Cargo is available - run tests first
Write-Host "[+] Rust toolchain detected. Running unit tests..." -ForegroundColor Green
cargo test --workspace

if ($LASTEXITCODE -ne 0) {
    Write-Host ""
    Write-Host "[x] Unit tests failed! Aborting compiler execution." -ForegroundColor Red
    Exit $LASTEXITCODE
}

Write-Host ""
Write-Host "[+] All unit tests passed successfully!" -ForegroundColor Green
Write-Host "[+] Building compiler binary..." -ForegroundColor Green
cargo build --release --quiet

if ($LASTEXITCODE -ne 0) {
    Write-Host "[x] Cargo build failed!" -ForegroundColor Red
    Exit $LASTEXITCODE
}

# 3. Handle arguments / REPL boot
Write-Host ""
if ($args.Count -eq 0) {
    Write-Host "[+] Launching OriginPM Interactive REPL shell..." -ForegroundColor Cyan
    Write-Host "--------------------------------------------------" -ForegroundColor Gray
    & cargo run --release --quiet
} else {
    Write-Host "[+] Executing OriginPM source compiler..." -ForegroundColor Cyan
    Write-Host "--------------------------------------------------" -ForegroundColor Gray
    & cargo run --release --quiet -- $args
}
