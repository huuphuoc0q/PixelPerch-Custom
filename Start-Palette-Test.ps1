$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
if (Get-Process -Name pixelperch -ErrorAction SilentlyContinue) {
    throw 'Quit the original PixelPerch from its tray menu before testing. Then run this script again.'
}
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw 'Install Rust with the MSVC toolchain and Visual Studio C++ Build Tools first.'
}
cargo build --release --locked
if ($LASTEXITCODE -ne 0) { throw 'Build failed. Original installation was not changed.' }
$test = Join-Path $PSScriptRoot 'palette-test'
$data = Join-Path $test 'data'
New-Item -ItemType Directory -Force -Path $data | Out-Null
Set-Content -LiteralPath (Join-Path $data 'palette-test.marker') -Value 'isolated startup' -Encoding ascii
$config = Join-Path $data 'config.toml'
if (-not (Test-Path -LiteralPath $config)) {
@'
[general]
start_with_windows = false
updates = false
[taskbar]
enabled = false
preview = false
'@ | Set-Content -LiteralPath $config -Encoding ascii
}
if (Get-Process -Name pixelperch -ErrorAction SilentlyContinue) { throw 'PixelPerch started during build. Quit it first.' }
Copy-Item -LiteralPath 'target\release\pixelperch.exe' -Destination (Join-Path $test 'pixelperch.exe') -Force
Start-Process -FilePath (Join-Path $test 'pixelperch.exe')
Write-Host 'Test copy launched. Press Alt+Space, type > notes, then Enter.'
