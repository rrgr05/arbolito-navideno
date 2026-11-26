# Compila el arbolito en release y genera el instalador con la versión de Cargo.toml.
# Para publicar una versión nueva: sube "version" en Cargo.toml y ejecuta este script.
# Se comprueba $LASTEXITCODE en cada paso (cargo escribe su progreso por stderr)
$raiz = Split-Path -Parent $PSScriptRoot
Set-Location $raiz

$version = (Select-String -Path 'Cargo.toml' -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
Write-Host "Versión: $version"

Get-Process arbolito_navidad -ErrorAction SilentlyContinue | Stop-Process -Force
cargo build --release
if ($LASTEXITCODE -ne 0) { throw "Falló la compilación" }

$iscc = @("$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe", "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe", "$env:ProgramFiles\Inno Setup 6\ISCC.exe") |
    Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $iscc) { throw "No se encontró Inno Setup 6 (ISCC.exe)" }

& $iscc /Q "/DMyAppVersion=$version" 'instalador\arbolito.iss'
if ($LASTEXITCODE -ne 0) { throw "Falló el instalador" }
Write-Host "Listo: dist\ArbolitoNavideno-Setup-$version.exe"
