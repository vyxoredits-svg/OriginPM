# OriginPM Release Build & Codegen Emitter
#
# This script compiles the compiler toolchain and lowers the math verification
# sample into standard textual LLVM IR assembly (.ll) for review.

Clear-Host

Write-Host "==================================================" -ForegroundColor Cyan
Write-Host "         OriginPM Native Codegen System (±)        " -ForegroundColor Cyan
Write-Host "==================================================" -ForegroundColor Cyan
Write-Host ""

# 1. Detect if Cargo is available
$CargoCheck = Get-Command cargo -ErrorAction SilentlyContinue

if (-not $CargoCheck) {
    Write-Host "[!] Rust toolchain is missing. Skipped automated compilation." -ForegroundColor Yellow
    Write-Host "Please install Rust (https://rustup.rs/) to compile our LLVM backend." -ForegroundColor White
    Exit 1
}

# 2. Build the compiler in release mode
Write-Host "[+] Rust toolchain detected. Compiling compiler release binary..." -ForegroundColor Green
cargo build --release

if ($LASTEXITCODE -ne 0) {
    Write-Host "[x] Cargo build failed!" -ForegroundColor Red
    Exit $LASTEXITCODE
}

Write-Host "[+] Compiler successfully compiled!" -ForegroundColor Green
Write-Host ""

# 3. Compile math sample to LLVM IR
$MathSample = Join-Path $PSScriptRoot "examples/math_test.opm"
$OutputBinary = Join-Path $PSScriptRoot "examples/math_test.exe"
$OutputIR = Join-Path $PSScriptRoot "examples/math_test.exe.ll"

Write-Host "[+] Lowering '$MathSample' to LLVM IR..." -ForegroundColor Green

& cargo run --release --quiet -- $MathSample -o $OutputBinary

Write-Host ""
Write-Host "==================================================" -ForegroundColor Cyan
Write-Host "                 Lowering Report                  " -ForegroundColor Cyan
Write-Host "==================================================" -ForegroundColor Cyan
Write-Host ""

if (Test-Path $OutputIR) {
    Write-Host "[+] LLVM IR LOWERING SUCCESSFUL: $OutputIR" -ForegroundColor Green
    Write-Host ""
    Write-Host "Generated LLVM Assembly Snapshot:" -ForegroundColor Yellow
    Write-Host "--------------------------------------------------" -ForegroundColor Gray
    Get-Content $OutputIR -Head 20
    Write-Host "..." -ForegroundColor Gray
    Write-Host "--------------------------------------------------" -ForegroundColor Gray
} else {
    Write-Host "[x] Failed to generate LLVM IR file." -ForegroundColor Red
}

Write-Host ""
Write-Host "OriginPM is fully compiled and ready." -ForegroundColor Green
