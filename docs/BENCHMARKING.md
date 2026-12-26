# Browser delivery benchmarks

Run the Milestone 9 comparison with Firefox installed:

    python3 scripts/run-browser-smoke.py --benchmark
    node benchmarks/module-delivery.mjs

The existing Firefox runner keeps its normal no-argument smoke-test behavior. The Node benchmark
entry point forwards to the same runner. Its `--benchmark` mode builds the benchmark fixture three
times (eager, progressive, adaptive) in a temporary directory, then runs fresh headless Firefox
profiles against each build. By default it records three repetitions for each of eight delivery
scenarios and three local network profiles. Use `--repeat N` and `--network fast`,
`--network high-latency`, or `--network low-bandwidth` to adjust a manual run. Results are written
to `benchmarks/results/milestone-9-firefox.json` unless `--output PATH` is supplied. The adjacent
resources CSV contains one row per actual server request and its matching browser Resource Timing
values. The navigations CSV contains per-route resource deltas, durations, and cumulative totals;
the runs CSV records each repetition's initial render, connection signal, byte totals, and request
counts. The JSON contains environment, methodology, and aggregated results.

The fixture is an eight-route Myrid application. Each route is a literal dynamic import and shares
several TypeScript, TSX, and stylesheet dependencies. The browser records initial render after two
animation frames, each router navigation through route commit and two animation frames, and
cumulative Resource Timing counts and byte sizes before navigation and after every route.
`PerformanceResourceTiming` entries include URL, initiator, transfer and encoded/decoded body sizes,
start time, and duration. The local server independently records request paths, status, start/end
times, duplicate requests, and actual response-body bytes. Initial JavaScript and CSS bytes and
request counts are reported separately.

The fast profile adds 10 ms per request and caps aggregate response transfer at 8 MiB/s. The
high-latency profile adds 250 ms per request at the same transfer rate. The low-bandwidth profile
adds 10 ms per request and caps aggregate response transfer at 128 KiB/s. These controls shape
responses from the local server; they do not represent a particular carrier or physical network.
The result file records Firefox, OS/kernel, CPU, memory, Python/Rust versions, repository revision
and dirty state, network settings, and each repetition.

Every network profile runs eager and progressive delivery, adaptive with Firefox's unchanged
`navigator.connection`, and five deterministic adaptive signal cases: favorable 4g, high RTT, low
downlink, data-saving enabled, and connection information unavailable. The browser verifies that
eager and favorable adaptive delivery request all eight lazy routes before navigation, while
progressive and each conservative adaptive case request none. Adaptive-default records the
installed Firefox capability. The injected connection hints exercise the decision branches; the
server profiles independently exercise actual transfer delay and rate.

The report contains measurements, not CI pass/fail timing thresholds. Route completion includes
module/style transfer, router commit, and two animation frames; it does not isolate JavaScript
execution time. Resource Timing durations and server timestamps can be inspected for the transfer
portion. Re-run on the target machine when comparing changes; compare medians and captured
request/transfer records within the same environment.

To retain the manifest-derived asset-size report without starting Firefox, run
`node benchmarks/module-delivery.mjs --assets-only`. That mode uses the same real application
fixture but does not measure browser requests or timing.

## Recorded baseline

Captured 2026-12-26 with Firefox 162.0.2 on Linux 7.3.9-1-cachyos, Intel Core i7-4790S,
8 logical CPUs, and 7.63 GiB RAM. The toolchain was Python 3.14.10 and rustc 1.100.1. The
measurement used commit 994e563 with a dirty working tree containing the Milestone 9 changes.
Each row below is the median of three runs. Route median/p95 use 24 navigations (eight routes in
each repetition). Transfer sizes are Firefox Resource Timing `transferSize` values. The result
contains 72 runs (eight delivery scenarios × three server profiles × three repetitions), 576 route
navigations, 2,736 server request rows, and 2,664 browser resource timing matches. Every run
completed all eight routes; all server statuses were 200 or expected 204 favicon responses, and no
duplicate server asset paths were observed.

| Profile | Scenario | Initial render ms | Navigation median / p95 ms | Before first route → after eight routes bytes | Lazy routes before navigation |
| --- | --- | ---: | ---: | ---: | ---: |
| Fast | Eager | 907 | 34 / 41 | 95,971 → 95,971 | 8 |
| Fast | Progressive | 784 | 126.5 / 367 | 67,154 → 95,977 | 0 |
| Fast | Adaptive, Firefox default | 808 | 80.5 / 133 | 67,151 → 95,974 | 0 |
| Fast | Adaptive, favorable signal | 714 | 33 / 43 | 95,974 → 95,974 | 8 |
| Fast | Adaptive, high RTT | 835 | 101 / 294 | 67,151 → 95,974 | 0 |
| Fast | Adaptive, low downlink | 772 | 109.5 / 274 | 67,151 → 95,974 | 0 |
| Fast | Adaptive, data saving | 777 | 109.5 / 333 | 67,151 → 95,974 | 0 |
| Fast | Adaptive, unavailable info | 1,106 | 94 / 176 | 67,151 → 95,974 | 0 |
| High latency | Eager | 1,513 | 35 / 57 | 95,971 → 95,971 | 8 |
| High latency | Progressive | 1,495 | 534 / 884 | 67,154 → 95,977 | 0 |
| High latency | Adaptive, Firefox default | 1,554 | 541.5 / 868 | 67,151 → 95,974 | 0 |
| High latency | Adaptive, favorable signal | 1,541 | 32.5 / 50 | 95,974 → 95,974 | 8 |
| High latency | Adaptive, high RTT | 1,307 | 538.5 / 910 | 67,151 → 95,974 | 0 |
| High latency | Adaptive, low downlink | 1,363 | 541.5 / 878 | 67,151 → 95,974 | 0 |
| High latency | Adaptive, data saving | 1,568 | 538 / 941 | 67,151 → 95,974 | 0 |
| High latency | Adaptive, unavailable info | 1,580 | 537.5 / 904 | 67,151 → 95,974 | 0 |
| Low bandwidth | Eager | 1,363 | 33 / 56 | 95,971 → 95,971 | 8 |
| Low bandwidth | Progressive | 1,359 | 146 / 229 | 67,154 → 95,977 | 0 |
| Low bandwidth | Adaptive, Firefox default | 1,282 | 140.5 / 215 | 67,151 → 95,974 | 0 |
| Low bandwidth | Adaptive, favorable signal | 1,296 | 33 / 49 | 95,974 → 95,974 | 8 |
| Low bandwidth | Adaptive, high RTT | 1,147 | 101.5 / 151 | 67,151 → 95,974 | 0 |
| Low bandwidth | Adaptive, low downlink | 1,215 | 135.5 / 232 | 67,151 → 95,974 | 0 |
| Low bandwidth | Adaptive, data saving | 1,289 | 154.5 / 251 | 67,151 → 95,974 | 0 |
| Low bandwidth | Adaptive, unavailable info | 1,320 | 163.5 / 262 | 67,151 → 95,974 | 0 |

Before-navigation Resource Timing contained 37 requests for preload cases and five for progressive
or conservative adaptive cases. Preload cases transferred about 90.5 KB of JavaScript and 5.2 KB
of CSS before a route visit. Progressive and fallback cases transferred about 66.4 KB of
JavaScript and 0.4 KB of CSS initially. After all eight routes, each policy transferred about
96 KB. The detailed JSON summary also reports separate JavaScript/CSS bytes, request counts,
duplicate-resource counts, server bytes, and route measurements. These timings describe this
machine and the localhost profiles, not general performance guarantees.
