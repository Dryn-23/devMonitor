param([int]$Seconds = 60, [int]$Interval = 5, [string]$Output = 'artifacts\idle.json')
$ErrorActionPreference = 'Stop'
$rootProcess = @(Get-Process -Name devmonitor)
if ($rootProcess.Count -ne 1) { throw "Run exactly one DevMonitor instance." }
$rootId = $rootProcess[0].Id
$threads = [Environment]::ProcessorCount
function Get-WidgetProcesses([int]$Parent) {
    $query = "ParentProcessId=$Parent AND (Name='msedgewebview2.exe' OR Name='codex.exe')"
    foreach ($item in (Get-CimInstance Win32_Process -Filter $query -Property ProcessId,Name)) {
        $item.ProcessId
        Get-WidgetProcesses $item.ProcessId
    }
}
$watch = [Diagnostics.Stopwatch]::StartNew()
$samples = @()
do {
    $ids = @($rootId) + @(Get-WidgetProcesses $rootId)
    $procs = @(Get-Process -Id $ids -ErrorAction SilentlyContinue)
    $root = $procs | Where-Object Id -eq $rootId
    if (!$root) { throw 'Widget exited during sample' }
    $filter = ($ids | ForEach-Object { "IDProcess=$_" }) -join ' OR '
    $mem = Get-CimInstance Win32_PerfRawData_PerfProc_Process -Filter $filter -Property WorkingSetPrivate,IDProcess -ErrorAction SilentlyContinue
    $samples += [ordered]@{
        seconds = [math]::Round($watch.Elapsed.TotalSeconds,3)
        count = $procs.Count
        processes = ($procs.Id | Sort-Object) -join ','
        cpuSeconds = ($procs | Measure-Object CPU -Sum).Sum
        hostWorkingMiB = [math]::Round($root.WorkingSet64 / 1MB,2)
        workingMiB = [math]::Round(($procs | Measure-Object WorkingSet64 -Sum).Sum / 1MB,2)
        privateBytesMiB = [math]::Round(($procs | Measure-Object PrivateMemorySize64 -Sum).Sum / 1MB,2)
        privateWorkingMiB = if (@($mem).Count -eq $procs.Count) { [math]::Round(($mem | Measure-Object WorkingSetPrivate -Sum).Sum / 1MB,2) } else { $null }
    }
    if ($watch.Elapsed.TotalSeconds -ge $Seconds) { break }
    Start-Sleep -Seconds $Interval
} while ($true)
$duration = $samples[-1].seconds - $samples[0].seconds
$stable = @($samples.processes | Select-Object -Unique).Count -eq 1
$result = [ordered]@{
    date = (Get-Date).ToString('o')
    logicalProcessors = $threads
    elapsed = $duration
    stableProcesses = $stable
    machineCPUPercent = if ($stable) { [math]::Round(100 * ($samples[-1].cpuSeconds - $samples[0].cpuSeconds) / $duration / $threads,4) } else { $null }
    samples = $samples
}
New-Item -ItemType Directory -Force (Split-Path $Output) | Out-Null
$result | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath $Output
[pscustomobject]$result | Select-Object date,logicalProcessors,elapsed,stableProcesses,machineCPUPercent | Format-List
$samples | ForEach-Object { [pscustomobject]$_ } | Format-Table seconds,count,hostWorkingMiB,workingMiB,privateWorkingMiB,privateBytesMiB
