# DevMonitor 0.2.0 · Windows performance

## Result

Regular monitoring used **72.33 MiB of private resident memory on average**, down 51.5%. The summed working sets averaged **276.17 MiB**, down 47.1%. The whole-tree 150 MB goal is still open. Shared pages can be counted multiple times in a working-set sum. Private working set omits shared memory. Both values are included, along with private committed bytes, which can include pages outside RAM. 150 decimal MB equals approximately 143.05 MiB.

| Full process tree | Installed 0.1.1 | Installed 0.2.0 |
| --- | ---: | ---: |
| Elapsed seconds | 130.025 | 130.026 |
| Samples | 600 | 595 |
| CPU, percentage of machine | 0.46641% | 0.35675% |
| Private working set, mean | 149.177 MiB | 72.328 MiB |
| Private working set, 95th percentile | 137.703 MiB | 78.176 MiB |
| Private working set, peak | 1,149.520 MiB | 79.520 MiB |
| Summed working sets, mean | 521.806 MiB | 276.174 MiB |
| Summed working sets, peak | 1,541.563 MiB | 301.691 MiB |
| Private commit, mean | 283.811 MiB | 254.224 MiB |
| Private commit, peak | 1,287.797 MiB | 258.328 MiB |
| Live processes | 7–9 | 11 |

**Cold starts remain expensive.** The separate 90.159-second launch capture peaked at 1,155.098 MiB private resident, 1,525.488 MiB summed working sets and 1,255.707 MiB private commit. Even with ordinary reads serialized, a single cold Codex CLI reached 1,027.547 MiB. A launch, server replacement, long interval or additional uncached profile can reintroduce this cost. The warm-run peak reduction of 93.1% is scoped to recurring refreshes.

**Tray operation.** A separate 78.189-second hidden-window capture averaged 0.1224% CPU, 60.525 MiB private resident, 242.326 MiB summed working sets and 254.586 MiB private commit. Eleven processes were observed. Two successful reads per Codex profile arrived while the window was hidden. Opening DevMonitor again restored the original instance with updated values. The tray result is excluded from the matched pair.

## Method and limits

On 2027-01-01 local time, Windows build 26300, 16 logical processors, WebView2 159.0.4402.78 and Codex CLI 0.175.0. The baseline was captured before replacing the installed 0.1.1 binary from checkpoint `3eb05e7`. Both installed builds used the same workstation, logged-in profiles, 340 px Detailed dashboard, two columns, 125% text, dark dense theme, expanded 32-week heatmap and animations. Both measurements started after warm-up with the same 60-second Codex and 300-second GitHub intervals. Each window included four scheduled Codex checks and fell between GitHub refreshes. No manual refresh or layout interaction was requested during either sample. The dashboard remained open during both runs. Normal desktop activity could cover the widget. Exact focus history, other applications, warm-up duration, process scheduling, account values and network latency were not controlled. One matched pair provides limited evidence for other machines.

The [sampler](../scripts/tree.ps1) starts at the single widget PID. Its [Windows helper](../scripts/TreeSample.cs) rebuilds the complete descendant tree by parent PID at a requested 200 ms interval. It samples [Windows memory counters](https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-process_memory_counters_ex2) and retains query handles to capture final user and kernel time for observed processes that exit. It does not read command lines, profile data or credentials. Individual processes or peaks entirely between samples can be missed. CPU is summed CPU seconds divided by measured elapsed seconds and 16, times 100. Each memory sample sums the tree, then the summary takes the arithmetic mean, p95 and maximum. The first exploratory measurement used the older sampler, which dropped the CPU result on process turnover. Its results are excluded from this comparison.

## Attribution and changes

| Component | Mean private MiB before → after | CPU seconds before → after |
| --- | ---: | ---: |
| Rust host | 5.923 → 6.374 | 0.125 → 0.750 |
| All WebView2 processes | 112.834 → 34.100 | 3.297 → 6.375 |
| Codex servers | 30.341 → 30.853 | 6.234 → 0.297 |
| Other descendants including console hosts | 0.078 → 1.000 | 0.047 → 0.000 |

- Repeated CLI startups dominated the peaks. Reusing at most two verified, UUID-scoped processes traded extra resident processes for lower recurring startup overhead. Scheduled reads still request live quotas, lifetime usage and identity confirmation. The first candidate without inactivity handling averaged 162.757 MiB private resident and 0.92492% CPU. That intermediate run prompted another change.
- The final build uses [WebView2's documented low-memory target](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/performance) during inactivity and restores normal on input. The runtime can page data back in. Committed memory fell less than residency. The host and WebView2 used more CPU in this pair, offset by the reduction in CLI work. Total CPU declined 23.5%. The experiment measured the combined changes. It cannot isolate each feature’s effect.
- The UI uses account events, memoized cards and calendar, display deadlines, hidden-window suspension of UI timers and transform-based meter transitions. The production JS asset fell from 373,730 to 261,145 bytes. The scheduler avoids unconditional five-second scans. Sync writes update the affected profile and successful history in a transaction without rebuilding unrelated calendar or settings records.

## Reproduction

Run from the repository root with a warmed installed widget on a supported x64 Windows build. Keep the schedule and visible layout consistent. Each command records one run or summarizes existing evidence.

```powershell
./scripts/tree.ps1 -Seconds 130 -IntervalMs 200 -Output artifacts\repeat.csv
node.exe scripts/summary.mjs artifacts/0.2.0/tree-011.csv artifacts/0.2.0/tree-final.csv
```

The ignored local folder `artifacts/0.2.0` contains the two matched CSVs, `final-start.csv` for launch, `tree-tray.csv` for hidden operation and `tree-020.csv` for the preliminary candidate. A longer soak and cold-launch optimization remain open.

---

# Historical measurements through 0.1.1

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
