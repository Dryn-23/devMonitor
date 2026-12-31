$root = Split-Path $PSScriptRoot -Parent
if (Test-Path "$root\.tooling\cargo\bin\rustup.exe") {
  $env:CARGO_HOME="$root\.tooling\cargo"
  $env:RUSTUP_HOME="$root\.tooling\rustup"
  $env:PATH="$env:CARGO_HOME\bin;$root\.tooling\w64devkit\bin;$env:PATH"
  $env:CARGO_BUILD_JOBS='6'
}

