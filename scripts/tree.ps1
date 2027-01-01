# Windows x64 (updated Windows 10 22H2 or newer). Does not read command lines or process memory.
param([ValidateRange(1,86400)][int]$Seconds=135,
      [ValidateRange(50,5000)][int]$IntervalMs=200,
      [string]$Output='artifacts\tree.csv')
$ErrorActionPreference = 'Stop'
$root = @(Get-Process -Name devmonitor)
if ($root.Count -ne 1 -or [IntPtr]::Size -ne 8) { throw 'Run one DevMonitor instance and 64-bit PowerShell.' }
Add-Type -Path (Join-Path $PSScriptRoot 'TreeSample.cs')
New-Item -ItemType Directory -Force (Split-Path $Output) | Out-Null
$path = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Output)
Write-Output "Sampling version $($root[0].FileVersion) with $([Environment]::ProcessorCount) logical processors at $((Get-Date).ToString('o'))"
[TreeSample]::Run($root[0].Id,$Seconds,$IntervalMs,$path)
node.exe "$PSScriptRoot\summary.mjs" $path
