# Module delivery benchmark

Run the browser benchmark from the repository root:

    node benchmarks/module-delivery.mjs

This existing entry point forwards to the Firefox runner's benchmark mode. It uses the actual
eight-route application in examples/benchmark, compiles eager, progressive, and adaptive builds in
temporary directories, and records repeated browser measurements, actual requests, transfer
sizes, route completion, and cumulative resources. See [docs/BENCHMARKING.md](../docs/BENCHMARKING.md) for the controlled
profiles, methodology, current results, and runner options.

The previous manifest-derived asset-size report remains available with:

    node benchmarks/module-delivery.mjs --assets-only

Asset sizes and scheduled request counts are build outputs. Use the default browser mode for
observed browser transfers and timings. No machine-dependent performance threshold is part of CI.
