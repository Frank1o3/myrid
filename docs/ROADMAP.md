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

## Milestone 2 — Reactive runtime and targeted updates

- [x] Add a separate first-party browser runtime with signals, effects, dynamic dependency tracking,
  effect disposal, cleanup callbacks, and nested-effect ownership.
- [x] Extend the compiler for named runtime imports, local initialized `const` declarations, and
  expression children backed by stable text nodes and targeted updates.
- [x] Keep event bindings in static DOM creation and verify they update reactive state without
  duplicate registration.
- [ ] Define general component invocation and child/property semantics.

**Status:** The reactive runtime and counter slice are implemented and browser-smoke tested.
Application and component lifecycle work is tracked in Milestone 3.

## Milestone 3 — Lifecycle and ownership infrastructure

- [x] Add root and nested owner scopes for effects, nested scopes, cleanup callbacks, and listeners.
- [x] Define deterministic recursive disposal, cleanup ordering, idempotence, and cleanup error
  handling.
- [x] Add a mounted application handle, remove generated DOM on disposal, and dispose the prior
  Myrid mount when mounting again on the same target.
- [x] Register generated event listeners with the application owner and remove them on disposal.
- [x] Test runtime ownership and actual browser mount, unmount, and remount behavior.

**Status:** The application-level lifecycle foundation is implemented. General component
composition, component-local mount semantics, and restoration of content replaced at mount time are
not part of this milestone.

## Milestone 4 — Project graph and modular output

- [x] Build a deterministic graph of reachable local TypeScript and TSX modules, static imports,
  re-exports, configured entries, and the first-party runtime.
- [x] Resolve relative imports with explicit/extensionless/index rules and reject root escapes.
- [x] Identify shared and unused source modules, duplicate references, and circular dependency
  groups without rejecting valid cycles.
- [x] Emit one content-fingerprinted browser ES module per reachable source module and preserve
  native import/export boundaries.
- [x] Generate a versioned manifest with entry files, module relationships, final-byte hashes, and
  graph analysis.
- [x] Support additional named entries using `[entries]` in `myrid.toml`.
- [ ] Add export-level validation and tree shaking after module semantics are broader.
- [ ] Add dynamic route/feature imports as part of route-level loading work.

**Status:** The static project-graph foundation is implemented. General component composition,
package resolution, dynamic imports, route navigation, and export-level tree shaking remain outside
this milestone.

**Exit criteria:** multiple named entries can share local modules; output is deterministic and
browser-native; missing and escaping imports receive source-located diagnostics; cycles and module
relationships are represented in the manifest.

## Milestone 5 — SPA router and static deployment

- Add client-side route matching and navigation.
- Define loading, error, and not-found behavior.
- Document static-host fallback rules.
- Add an example static deployment configuration.

**Exit criteria:** direct navigation to application routes works with a proper host fallback; missing assets still return 404.

## Milestone 6 — Styling pipeline and developer server

- Support external CSS and a clearly defined component style strategy.
- Add file watching and incremental rebuilds.
- Add a development server and a release-like preview mode.
- Add diagnostics and source maps where practical.

**Exit criteria:** editing a component or stylesheet updates the preview and reports useful errors without confusing development and production output.

## Milestone 7 — First-party communication libraries

- Add typed wrappers for Fetch, WebSocket, EventSource, and Streams.
- Define cancellation, timeout, errors, auth hooks, and reconnection semantics.
- Test network failures and lifecycle cleanup.

**Exit criteria:** examples use the first-party client without Axios and handle failure states predictably.

## Milestone 8 — FastAPI integration

- Create an independently installable Python package.
- Serve compiled static output and implement explicit SPA fallback behavior.
- Avoid swallowing API, WebSocket, or missing-asset routes.
- Add OpenAPI-to-TypeScript generation as a separately testable feature.

**Exit criteria:** a documented FastAPI example serves the static SPA and its API/WebSocket endpoints without coupling FastAPI to the compiler.

## Milestone 9 — Optimization, adaptive delivery, and reporting

- Add benchmark fixtures and baseline measurements.
- Implement additional safe optimization passes.
- Add optimization reports and original/generated inspection.
- Compare eager, progressive, and hybrid loading strategies.
- Add adaptive selection only when data shows it improves time to useful content.

**Exit criteria:** repeatable benchmarks, documented semantic guarantees, and a tested fallback when connection-quality signals are unavailable.

## Milestone 10 — Editor and ecosystem tooling

- Add Myrid VS Code commands, snippets, diagnostics, and project helpers.
- Add an LSP if framework-specific language intelligence warrants it.
- Add formatter/linter rules once syntax and style conventions are stable.
- Expand docs, examples, compatibility tests, and release automation.

**Exit criteria:** a new user can create, edit, run, inspect, test, and build an example application using documented tools.
