# Run from the project root with the app closed and the toolchain on PATH.
param([switch]$BundleOnly)
$ErrorActionPreference='Stop'
. "$PSScriptRoot\env.ps1"
Set-Location (Split-Path $PSScriptRoot -Parent)
if ($BundleOnly) {
    npm.cmd run tauri bundle -- --bundles nsis
} else {
    npm.cmd run tauri build -- --bundles nsis
}
if ($LASTEXITCODE -ne 0) { throw 'Tauri packaging failed' }
$release=Join-Path $PWD 'src-tauri\target\release'
$version=(Get-Content package.json -Raw | ConvertFrom-Json).version
$installer="DevMonitor_$($version)_x64-setup.exe"
$portable="DevMonitor_$($version)_x64-portable.zip"
New-Item -ItemType Directory -Path artifacts\portable -Force | Out-Null
Copy-Item -LiteralPath "$release\bundle\nsis\$installer" -Destination artifacts
$files=@("$release\devmonitor.exe")
# The GNU build links WebView2Loader dynamically. Keep it beside the EXE.
if(Test-Path "$release\WebView2Loader.dll") { $files+="$release\WebView2Loader.dll" }
Copy-Item -LiteralPath $files -Destination artifacts\portable
Compress-Archive -LiteralPath $files -DestinationPath "artifacts\$portable" -Force
$hashes = Get-FileHash -Algorithm SHA256 -LiteralPath "artifacts\$installer","artifacts\$portable"
$hashes | ForEach-Object { "$($_.Hash)  $(Split-Path $_.Path -Leaf)" } | Set-Content artifacts\SHA256SUMS.txt -Encoding ascii
Get-Content artifacts\SHA256SUMS.txt
