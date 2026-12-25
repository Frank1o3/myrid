# Myrid implementation roadmap

The roadmap is deliberately milestone-based. Do not start every subsystem at once. Each milestone should end with a runnable result, tests, updated docs, and a short report of known limitations.

## Milestone 0 — Repository foundation

- Verify the root Cargo virtual workspace and repository hygiene.
- Establish focused crate and package boundaries only where needed.
- Add formatting, linting, test, and CI conventions.
- Record Rust toolchain/MSRV and JavaScript package-manager choices.

**Exit criteria:** clean workspace metadata, documented commands, formatting and basic CI checks working.

## Milestone 1 — Minimal compiler vertical slice

- Provide a small CLI with a `build` command.
- Discover a minimal Myrid project configuration and entry point.
- Parse a deliberately small, documented TSX subset using a maintained parser/tooling dependency.
- Lower a simple component into ordinary browser JavaScript.
- Emit a minimal `dist/index.html` and JavaScript asset.
- Produce useful source-located diagnostics for invalid input.

**Exit criteria:** a tiny example compiles and runs in a browser without React. Include golden tests for generated output and at least one browser smoke test if the environment supports it.

## Milestone 2 — Component and runtime foundation

- [x] Add a separate first-party browser runtime with signals, effects, dynamic dependency tracking,
  effect disposal, cleanup callbacks, and nested-effect ownership.
- [x] Extend the compiler for named runtime imports, local initialized `const` declarations, and
  expression children backed by stable text nodes and targeted updates.
- [x] Keep event bindings in static DOM creation and verify they update reactive state without
  duplicate registration.
- [ ] Define general component invocation, child/property semantics, component ownership, unmount
  disposal, and event-listener lifecycle behavior.

**Status:** The reactive runtime and counter slice are implemented and browser-smoke tested. The
broader milestone remains incomplete: the compiler still invokes one `App` function once, and
there is no component mount/unmount lifecycle for disposing an application's effects or event
listeners. Runtime effect subscriptions can be disposed through the returned disposer.

## Milestone 3 — Project graph and modular bundling

- Build an explicit dependency graph.
- Resolve local modules and exports.
- Add static dependency deduplication and safe tree shaking where supported.
- Emit hashed ES modules and a manifest.
- Add dynamic route/feature imports and cache-friendly asset names.

**Exit criteria:** two routes build as independent chunks; navigating to the second route loads its chunk without a document reload; repeat navigation can reuse cached modules.

## Milestone 4 — SPA router and static deployment

- Add client-side route matching and navigation.
- Define loading, error, and not-found behavior.
- Document static-host fallback rules.
- Add an example static deployment configuration.

**Exit criteria:** direct navigation to application routes works with a proper host fallback; missing assets still return 404.

## Milestone 5 — Styling pipeline and developer server

- Support external CSS and a clearly defined component style strategy.
- Add file watching and incremental rebuilds.
- Add a development server and a release-like preview mode.
- Add diagnostics and source maps where practical.

**Exit criteria:** editing a component or stylesheet updates the preview and reports useful errors without confusing development and production output.

## Milestone 6 — First-party communication libraries

- Add typed wrappers for Fetch, WebSocket, EventSource, and Streams.
- Define cancellation, timeout, errors, auth hooks, and reconnection semantics.
- Test network failures and lifecycle cleanup.

**Exit criteria:** examples use the first-party client without Axios and handle failure states predictably.

## Milestone 7 — FastAPI integration

- Create an independently installable Python package.
- Serve compiled static output and implement explicit SPA fallback behavior.
- Avoid swallowing API, WebSocket, or missing-asset routes.
- Add OpenAPI-to-TypeScript generation as a separately testable feature.

**Exit criteria:** a documented FastAPI example serves the static SPA and its API/WebSocket endpoints without coupling FastAPI to the compiler.

## Milestone 8 — Optimization, adaptive delivery, and reporting

- Add benchmark fixtures and baseline measurements.
- Implement additional safe optimization passes.
- Add optimization reports and original/generated inspection.
- Compare eager, progressive, and hybrid loading strategies.
- Add adaptive selection only when data shows it improves time to useful content.

**Exit criteria:** repeatable benchmarks, documented semantic guarantees, and a tested fallback when connection-quality signals are unavailable.

## Milestone 9 — Editor and ecosystem tooling

- Add Myrid VS Code commands, snippets, diagnostics, and project helpers.
- Add an LSP if framework-specific language intelligence warrants it.
- Add formatter/linter rules once syntax and style conventions are stable.
- Expand docs, examples, compatibility tests, and release automation.

**Exit criteria:** a new user can create, edit, run, inspect, test, and build an example application using documented tools.
