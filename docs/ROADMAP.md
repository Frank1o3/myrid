# Myrid implementation roadmap

The roadmap is deliberately milestone-based. Do not start every subsystem at once. Each milestone should end with a runnable result, tests, updated docs, and a short report of known limitations.

## Milestone 1 — Compiler foundation

- [x] Provide a small CLI with a `build` command.
- [x] Discover a minimal Myrid project configuration and entry point.
- [x] Parse a deliberately small, documented TSX subset using Oxc.
- [x] Lower a simple component into ordinary browser JavaScript.
- [x] Emit a minimal `dist/index.html` and JavaScript asset.
- [x] Produce useful source-located diagnostics for invalid input.

**Exit criteria:** a tiny example compiles and runs in a browser without React, with golden output and browser smoke verification.

## Milestone 2 — Reactive runtime

- [x] Add a separate first-party browser runtime with signals, effects, dynamic dependency tracking,
      effect disposal, cleanup callbacks, and nested-effect ownership.
- [x] Extend the compiler for named runtime imports, local initialized `const` declarations, and
      expression children backed by stable text nodes and targeted updates.
- [x] Keep event bindings in static DOM creation and verify they update reactive state without
      duplicate registration.

**Status:** Implemented and browser-smoke tested.

## Milestone 3 — Lifecycle and ownership

- [x] Add root and nested owner scopes for effects, nested scopes, cleanup callbacks, and listeners.
- [x] Define deterministic recursive disposal, cleanup ordering, idempotence, and cleanup error
      handling.
- [x] Add a mounted application handle, remove generated DOM on disposal, and dispose the prior
      Myrid mount when mounting again on the same target.
- [x] Register generated event listeners with the application owner and remove them on disposal.
- [x] Test runtime ownership and actual browser mount, unmount, and remount behavior.

**Status:** Implemented and browser-smoke tested.

## Milestone 4 — Project graph and bundling

- [x] Build a deterministic graph of reachable local TypeScript and TSX modules, static imports,
      re-exports, configured entries, and the first-party runtime.
- [x] Resolve relative imports with explicit/extensionless/trailing-slash/index rules and reject
      root escapes (including symlinks).
- [x] Identify shared and unused source modules, duplicate references, and circular dependency
      groups without rejecting valid cycles.
- [x] Emit one content-fingerprinted browser ES module per reachable source module and preserve
      native import/export boundaries.
- [x] Generate a versioned manifest with entry files, module relationships, final-byte hashes, and
      graph analysis.
- [x] Support additional named entries using `[entries]` in `myrid.toml`.
- [ ] Add export-level validation and tree shaking after module semantics are broader.
- [ ] Add dynamic route/feature imports as part of route-level loading work.

**Status:** Implemented and verified.

## Milestone 5 — Component composition

- [x] Lower JSX across all reachable `.tsx` modules before Oxc TypeScript type removal.
- [x] Support reusable function components (named and default exports, arrow components, member
      references, typed props interfaces/type aliases, and destructured props) without auto-mounting on
      import.
- [x] Pass isolated props objects without auto-unwrapping signals; support static/dynamic DOM
      attributes and owner-scoped event handlers (`onClick`, `onInput`, `onChange`, `onSubmit`,
      `onFocus`, `onBlur`, `onKeyDown`, `onKeyUp`).
- [x] Implement opaque lazy default `children` via `createChildren` and reactive persistent-marker
      insertion via `insert` (including array children matching `MyridChildren`).
- [x] Give every mounted and nested component instance an independent `createOwner` scope with
      recursive disposal, listener cleanup, and partial-initialization rollback on render errors.
- [x] Add compiler, runtime, and browser smoke tests covering composition, props, lazy children,
      array children, signal props, independent lifecycle, conditional toggling, and error handling.
- [ ] Add named slots, fragments, multi-root components, and keyed list reconciliation in future
      language/runtime work.

**Status:** Implemented and verified.

## Milestone 6 — Codebase size governance

- [x] Establish a centralized physical line-count policy in `scripts/file-size-policy.json` with
      documented classification precedence, exclusions, and strict exception requirements.
- [x] Implement a zero-dependency Node.js checker (`scripts/check-file-sizes.mjs`) and unit tests
      (`scripts/check-file-sizes.test.mjs`).
- [x] Audit the full repository, assess files approaching warning thresholds, and confirm zero
      unexplained hard-limit violations.
- [x] Document module organization in `docs/engineering/CODE_ORGANIZATION.md` and policy details in
      `docs/engineering/FILE_SIZE_POLICY.md`.
- [x] Add a concise repository navigation protocol to `AGENTS.md`.
- [x] Complete the Milestone 5 regression checks (test-count delta audit and `MyridChildren` array
      runtime alignment).

**Status:** Implemented and verified. (No CI configuration exists in the repository yet; integrate
`npm run check:file-sizes` when CI is introduced.)

## Milestone 7 — Styling and CSS compilation

- [x] Select and document a maintained Rust CSS parser/transformer with CSS Modules support and
      record its license and feature tradeoffs.
- [x] Add project-graph edges for global CSS and default CSS Module imports, with source-located
      missing-path and root-escape diagnostics.
- [x] Compile standard CSS, media queries, keyframes, custom properties, and nesting; minify
      production output and retain readable development output.
- [x] Generate deterministic, collision-free CSS Module class names and native ESM mapping files.
- [x] Emit hashed stylesheets and local `url()` assets, preserve HTTP(S)/data URLs, and rewrite
      safe local paths.
- [x] Add deterministic stylesheet ordering, deduplicated HTML links, and manifest schema version
      2 stylesheet and asset records.
- [x] Add parser, graph/output, hash, import-form, and real Firefox browser coverage.
- [ ] Add file watching, incremental rebuilds, a development server, preview mode, and CSS source
      maps in later work.

**Status:** Implemented and verified. Development and production builds are selected with
`mode = "development"` or `mode = "production"` in `myrid.toml`; editing a file still requires a
new `myrid build` invocation.

## Milestone 8 — SPA routing and static deployment

- [x] Add the separately maintained `@myrid/router` browser package and explicit compiler graph
      integration with one content-hashed router asset per build.
- [x] Support static and dynamic path matching, precedence, base paths, query/hash data,
      not-found components, programmatic navigation, native anchors, and browser back/forward.
- [x] Preserve the application shell and dispose route-local owners on successful transitions;
      clean failed route setup without replacing active DOM or history.
- [x] Add real-browser checks for navigation, link eligibility, route state cleanup, shell
      persistence, and route render errors.
- [x] Add scoped Nginx and FastAPI static deployment examples that preserve real asset 404s and
      isolate `/api` and `/ws` paths.
- [x] Document route matching, history, lifecycle/error semantics, deployment fallback, and cache
      behavior for the then-current Milestone 8 schema version 2 build.

**Status:** Implemented. Direct navigation and refresh are covered by the FastAPI response tests
and Firefox smoke test; deployment examples use the documented `/assets`, `/api`, and `/ws`
boundaries. Lazy route loading is now supported while the existing route owner lifecycle remains.

## Milestone 9 — Adaptive module delivery

- [x] Analyze and rewrite constrained literal dynamic imports, preserve native ESM caching, and
      reject project-root escapes; cover cycles and content-hash invalidation.
- [x] Support eager, progressive, and adaptive preload policies, including configured public asset
      bases, safe HTML attributes, and direct module-to-stylesheet links in manifest schema version 4.
- [x] Preserve lazy route lifecycle semantics across loader failure/retry, competing navigations,
      popstate, multiple RouterViews, and disposal during loading.
- [x] Benchmark an eight-route application in Firefox with actual request/transfer records,
      initial render and navigation completion measurements, cumulative resources, and controlled
      fast, high-latency, and low-bandwidth profiles plus adaptive connection-signal cases.
- [x] Run Milestone 1–8 regression suites and document benchmark methodology and results.

**Status:** Implemented and verified. Benchmark timings are recorded for comparison and are not
machine-dependent CI thresholds. See [`BENCHMARKING.md`](BENCHMARKING.md) for methods and results.

## Milestone 10 — Application toolchain and npm package integration

**Status:** Implemented and verified. The constrained browser-ESM resolver, installable npm
application example, safe project initialization, non-emitting compiler/TypeScript checks, Rust
development server, reachable-input rebuild watcher, and non-rebuilding preview command are
implemented. The package resolver reads the installed `node_modules` tree and does not make a
general npm, CommonJS, or package-manager compatibility claim.

- [x] Re-audit the committed Milestone 9 checkout, package workspace, CLI, compiler graph, tests,
      and existing gaps before implementation.
- [x] Resolve installed browser ESM packages as graph nodes, including exact exports, browser
      conditions, nested dependencies, static and dynamic imports, package-relative CSS/media, and
      package-instance-safe output identities.
- [x] Cover package boundaries, missing/blocked targets, malformed metadata, Node-only imports,
      ESM/CJS diagnostics, deterministic hashes, workspace links, and emitted static asset paths in
      compiler integration tests.
- [x] Document the current package-format and package-manager support matrix.
- [x] Add a Firefox fixture importing an external package and verify its emitted static JS, lazy
      CSS, stylesheet media, and manifest URLs resolve and execute under a `/npm/` public base.
- [x] Smoke-test a real browser-ESM package install/build with npm 12.2.3, Yarn Classic 1.22.22,
      and pnpm 12.31.0 on Node 26.15.0; pnpm's real virtual-store layout resolves. This is limited
      installer evidence, not a broad package-manager compatibility claim.
- [x] Defer CommonJS interop: reject declared CommonJS and ambiguous legacy `.js` entries, and add
      source-located regressions for direct/computed `require`, `module.require`, `module.exports`,
      `exports` assignments, and common transpiler-generated export mutations. A real `left-pad@1.3.0`
      npm install also fails with the actionable ambiguous-legacy-entry diagnostic. Any future CommonJS
      work needs explicit interop, cycle, and dynamic-require acceptance coverage.
- [x] Provide `examples/npm-app` with a committed npm lockfile, local first-party runtime/router
      dependencies, external `nanoid`, `tsconfig.json`, install/typecheck/build instructions, and a
      Firefox check for package execution, reactivity, lazy navigation, and emitted graph output.
- [x] Add safe `myrid init` with no-overwrite/path-boundary checks, current `myrid.toml`, a local
      runtime package, TypeScript config, TSX starter, and next-step instructions. `myrid check` runs
      non-emitting compiler analysis and TypeScript `--noEmit` when configured; absent checkers and
      absent `tsconfig.json` are reported explicitly.
- [x] Add `myrid dev`, file watching/rebuild invalidation, and non-rebuilding `myrid preview` as a
      separate tested development-loop slice.
- [x] Preserve Milestones 1–9 and file-size governance.

**Exit criteria:** an installed browser-ESM dependency and its reachable transitive closure build
into hashed static ESM output with package-boundary/security diagnostics; a documented support
matrix, project bootstrap/check workflow, reliable dev/preview behavior, browser verification, and
all required regressions pass. Unsupported module formats must fail with actionable diagnostics.

## Milestone 11 — Browser-facing package foundations

**Status:** In progress. The existing runtime, router, and client have been expanded; `@myrid/realtime`
and `@myrid/ui` now exist; and the compiler resolves all five package roots. These are tested
foundations, not a complete framework. See the [feature-completeness matrix](FRAMEWORK_COMPLETENESS.md)
for per-feature status and evidence.

- [x] Add lazy computed values, batching, untracking, scheduled effects, context, keyed lists,
      fragments, portals, refs, resources, and an error boundary to the runtime.
- [x] Add client request timeouts, nested query parameters, response categories, and owner cleanup;
      expand lazy route cancellation and programmatic navigation behavior.
- [x] Create `@myrid/realtime` for owner-aware WebSocket and EventSource transports.
- [x] Create `@myrid/ui` with accessible action, form, feedback, structural, tab, and dialog
      components plus theme variables.
- [x] Teach the compiler to emit the five first-party package graphs and compile the UI stylesheet;
      lower JSX fragments.
- [x] Add package suites, compiler integration coverage, browser interaction checks, declarations,
      package guides, and a feature-completeness matrix.
- [ ] Complete nested routes, route guards/data loaders, and a typed async navigation state.
- [ ] Add scoped async rendering fallbacks/transitions and the remaining requested UI primitives.
- [ ] Add separate integrated examples for HTTP forms, realtime updates, nested lazy routing, and
      all five packages together.
- [ ] Expand browser accessibility, SVG/custom-element, and spread-attribute coverage.

**Next sequence:** close the runtime/router/UI and integration gaps in this milestone, stabilize
their public contracts, then continue the compiler analysis and optimization phase.
D-025 records the five-package ownership model and compiler embedding boundary.

## Milestone 12 — Analyzer and production optimization

**Status:** In progress. Steps 1–2 add final emitted-code analysis, cross-module export resolution,
declaration dependencies, conservative side-effect classification, and build-time declaration and
module shaking. Steps 3–5 remain pending.

- [x] Resolve exports and re-exports across the final emitted module graph and build an explicit
      declaration dependency graph, including compiler-injected imports.
- [x] Classify top-level effects conservatively and document the narrow known-pure initializer set.
- [x] Shake unused declarations and modules while preserving uncertain behavior; verify injected
      JSX, lazy-style, and preload imports survive when used.
- [ ] Emit one shaken shared ESM asset per used first-party package.
- [ ] Add function, call graph, escape, and property analyses for safe follow-on optimizations.
- [ ] Minify emitted JavaScript and measure deterministic output size changes.
