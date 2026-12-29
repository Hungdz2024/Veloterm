$ErrorActionPreference = "Stop"

# Ensure cargo is on PATH
$cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
if (Test-Path $cargoBin) {
    $env:PATH = "$cargoBin;$env:PATH"
}

Write-Host "[1/2] Building VeloTerm (release)..." -ForegroundColor Cyan
cargo build --release -p veloterm

Write-Host "[2/2] Building standalone VeloTerm-Setup.exe (with embedded VeloTerm binary)..." -ForegroundColor Cyan
cargo build --release -p veloterm-installer --features embed-app

New-Item -ItemType Directory -Force -Path "dist" | Out-Null
Copy-Item "target\release\veloterm.exe" "dist\veloterm.exe" -Force
Copy-Item "target\release\veloterm-installer.exe" "dist\VeloTerm-Setup.exe" -Force

Write-Host ""
Write-Host "Build complete!" -ForegroundColor Green
Write-Host "  App:       $(Resolve-Path dist\veloterm.exe)"
Write-Host "  Installer: $(Resolve-Path dist\VeloTerm-Setup.exe)"
