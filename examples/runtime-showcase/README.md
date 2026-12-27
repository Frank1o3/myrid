# Myrid runtime showcase

A responsive, animated landing page built with TSX, CSS, and the Myrid browser runtime.

This example intentionally depends on **only** `@myrid/runtime`. It does not import the router, UI, HTTP client, or realtime packages. The visual treatment uses CSS animations and native HTML elements; the interactive signal panel demonstrates a real runtime update.

## Run from the repository root

1. Install the repository's npm dependencies with `npm install`.
2. Type-check the example with `npx tsc --project examples/runtime-showcase/tsconfig.json`.
3. Build the static application with `cargo run -p myrid-cli -- build examples/runtime-showcase`.

The build writes `examples/runtime-showcase/dist/index.html`, its manifest, and hashed browser assets. Serve that directory with any static HTTP server to view the result.

The example uses no remote images, fonts, animation libraries, or UI dependencies.
