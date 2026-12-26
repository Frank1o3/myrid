# Module delivery benchmark

Run `node benchmarks/module-delivery.mjs` from the repository root. The script builds a temporary
application with eight route modules, a shared TypeScript dependency, shell CSS, and distinct route
stylesheets under eager, progressive, and adaptive configurations. It reports emitted asset byte
counts and request counts derived from the manifest. Adaptive cases model fast 4G, high latency,
save-data, and unavailable connection information using the runtime heuristic.

This is a reproducible build-asset baseline. It does not measure browser transfer time, parse and
execution time, route completion time, cache behavior, or actual throttled connections. The current
environment has Firefox but no WebDriver/browser automation driver, so browser timings and
network-throttled measurements are not claimed. Do not interpret emitted byte totals as measured
speed improvements.

Baseline from the repository workspace on 2026-12-25 (bytes are generated asset sizes):

| Mode / condition | Initial JS bytes | Initial CSS bytes | Initial requests | Idle preload requests |
| --- | ---: | ---: | ---: | ---: |
| Eager | 25,216 | 37 | 3 | 18 |
| Progressive | 25,222 | 37 | 3 | 0 |
| Adaptive, fast 4G | 25,219 | 37 | 3 | 18 |
| Adaptive, high latency | 25,219 | 37 | 3 | 0 |
| Adaptive, save-data | 25,219 | 37 | 3 | 0 |
| Adaptive, information unavailable | 25,219 | 37 | 3 | 0 |

The script also reports 56,745 bytes of JS and 280 bytes of route CSS across all eight routes.
The difference of a few bytes in initial JS is the embedded delivery mode string. Request counts
include the shell, initial modules, and initial CSS; preload counts are scheduled resource URLs,
not observed network transfers.
