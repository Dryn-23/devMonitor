# Windows host measurements

The visible x64 release and the installed build were sampled on Windows build 26300, with 16 logical processors and WebView2 159.0.4402.78. No signed-in provider refresh ran during these measurements. These figures describe idle behavior on this host.

| Measure | Earlier dashboard | 0.1.0 installed build, GitHub setup panel |
| --- | ---: | ---: |
| Stable process count | 7 | 7 |
| Elapsed first to last sample | 85.152 s | 76.954 s |
| Samples | 16 | 15 |
| Mean CPU, whole-machine basis | 0.1227% | 0.0089% |
| Average app host working set | 33.19 MiB | 37.02 MiB |
| Combined private working set, mean | 102.83 MiB | 103.02 MiB |
| Combined private working set, peak | 104.84 MiB | 103.98 MiB |
| Combined private committed bytes, mean | 171.90 MiB | 180.92 MiB |
| Combined working sets, mean | 403.23 MiB | 417.28 MiB |
| Combined working sets, peak | 406.24 MiB | 418.58 MiB |

**PASS** for the 1% CPU target over both measured intervals. **FAIL** for a conservative 150 MB total memory target using summed working sets. Private resident pages were below that level. Summing working sets counts shared pages more than once, so it is an upper bound for attributable physical memory. Private committed bytes include nonresident allocations. The exact unique resident total was not measured.

## Method

The [measurement script](../scripts/measure.ps1) starts from one devmonitor.exe, traverses its WebView2 and Codex descendants, and samples cumulative CPU seconds, working sets, private committed bytes and the Windows private working set counter. Both runs had the same seven PIDs within each sampling interval. CPU is the total change in process CPU seconds divided by elapsed seconds and logical processor count, multiplied by 100. Timers and Windows counter overhead make the interval slightly longer than five seconds. Raw samples are in artifacts/idle.json and artifacts/installed-idle.json.

Launch to first discoverable window took 2,264 ms on the first installed build, 1,290 ms for the corrected portable copy and 1,779 ms on the 0.1.0 installed build. Timings include computer-use tool dispatch and window enumeration, exclude user sign-in, and are not isolated startup benchmarks. Hidden-window usage, 24-hour memory growth and battery consumption were not tested.

## 0.1.1 with live connections

With two Codex profiles and GitHub active, 26 samples over 82.553 seconds included a temporary eighth process. The host working set averaged 52.48 MiB. Private working sets averaged 165.42 MiB, peaking at 182.15 MiB. Combined working sets averaged 524.86 MiB and peaked at 575.78 MiB. The 150 MB preference was exceeded even on private resident memory. The script correctly suppressed its whole-interval CPU estimate because the process set changed. The earlier idle CPU result cannot be extrapolated to active syncing. Raw output is in `artifacts/connected-0.1.1.json`.
