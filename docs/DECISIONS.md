# Myrid architectural decisions

Status labels:

- **Settled**: the project direction has been agreed in principle.
- **Provisional**: use this direction for the first implementation, but revisit with evidence.
- **Open**: do not silently decide; evaluate and record the decision.

## D-001: Standard TypeScript and TSX syntax

**Status: Settled**

Use `.ts` and `.tsx`. Retain the standard TypeScript JSX grammar. Myrid defines the JSX types, component semantics, compiler lowering, and runtime behavior. No React dependency or compatibility promise.

## D-002: Rust compiler and JavaScript browser runtime

**Status: Settled**

Implement the compiler in Rust. Emit ordinary JavaScript ES modules, HTML, CSS, and a manifest. Keep the browser runtime small and first-party. Do not build a JavaScript VM or require WebAssembly for normal DOM work.

## D-003: Compiler IR

**Status: Settled**

Use a documented intermediate representation between source analysis and output planning/code generation. IR is an internal compiler boundary, not a required browser bytecode format.

## D-004: Fine-grained rendering

**Status: Settled**

Prefer signals/reactive dependencies and targeted DOM updates over mandatory virtual-DOM reconciliation. Finalize exact APIs through a small tested example.

## D-005: Static-first SPA deployment

**Status: Settled**

A production build is a static directory containing an HTML shell, hashed assets, independent modules/chunks, styles, and a manifest. Client-side navigation should not require a new HTML document for every route.

## D-006: Module delivery modes

**Status: Provisional**

Support eager, progressive, and adaptive delivery through native ES modules, dynamic imports, and browser caching. Adaptive is the default and uses conservative capability-aware decisions; missing connection signals fall back to progressive behavior. Keep the global build setting limited to the delivery mode and public base path.

## D-007: FastAPI is an optional first-class integration

**Status: Settled**

The frontend and compiler are backend-independent. The FastAPI integration is a separate Python package. It may serve the static output, but a CDN, Nginx, or another static host must also work.

## D-008: First-party browser communication layer

**Status: Settled**

Provide small typed wrappers over native `fetch`, `WebSocket`, `EventSource`, and Streams APIs. Do not require Axios or another HTTP client as a default dependency.

## D-009: Repository organization

**Status: Settled**

Use one Git repository. Use a Cargo workspace for Rust crates and a package-manager workspace for browser/Node packages when needed. Keep the Python FastAPI integration separately installable inside the same repository. Do not use Git submodules merely to organize internal directories.

## D-010: License

**Status: Provisional — confirm copyright holder before public release**

The intended license is BSD 3-Clause (`BSD-3-Clause`). The root `LICENSE` and Cargo workspace metadata should use this identifier. Ensure third-party dependency licenses remain respected and publish notices where required.

## D-011: TypeScript type-checking

**Status: Provisional**

Do not implement the complete TypeScript type system in Rust. Use TypeScript tooling for type-checking and evaluate Rust tooling for parsing/transforming TSX. Keep editor language-service version and build-time type-checker choices explicit.

## D-012: Obfuscation

**Status: Settled**

Obfuscation is optional and separate from semantic optimization and minification. It must never be marketed as a way to hide secrets or guarantee source-code confidentiality.

## D-013: Formatter, linter, and language server

**Status: Provisional**

Reuse VS Code's TypeScript support initially. Add Myrid-specific VS Code features and an LSP only when custom diagnostics or syntax semantics require them. Build a Rust formatter/linter when the framework has stable conventions worth enforcing.

## D-014: Initial TSX parser and code generation

**Status: Provisional — Milestone 1**

Use Oxc 0.164.0 for TSX parsing and JavaScript expression printing in the first compiler slice.
Myrid validates the supported component subset and lowers JSX directly to DOM operations; it does
not use Oxc's React-oriented JSX transform or generate React runtime calls. Keep TypeScript type
checking as a separate invocation of TypeScript tooling. Use Oxc's TypeScript transformer for
type-syntax removal in ordinary project modules, with its JSX transform explicitly disabled. JSX
lowering for the primary entry remains Myrid-owned.

The Oxc Rust crates are MIT licensed and support TSX parsing. Oxc 0.164 requires Rust 1.98; the
workspace currently declares `rust-version = "1.100.1"` alongside its dependency lockfile. The
parser, visitor, semantic builder, transformer, and code generator are compiled into
the Rust CLI; they add no browser runtime dependency. The transformer increases compiler build work
and is used only for TypeScript syntax removal and static syntax diagnostics. Revisit the version
and MSRV together if a later Oxc release or a different parser changes compatibility or maintenance
trade-offs.

Use Serde 1.0 with TOML 1.2.3 to deserialize the small local project configuration into a typed
structure. The standard library has no TOML parser. Both crates are MIT / Apache-2.0 licensed and
remain build-time dependencies; they are not included in generated browser assets. Oxc's related
Rust crates are MIT licensed and increase compiler build work, but likewise add no browser runtime
weight.

Use Serde JSON for deterministic manifest serialization and SHA-2 0.11 for SHA-256 asset and
manifest fingerprints (with lowercase hex encoding via a small internal `std::fmt::Write` helper
since `hybrid-array` 0.4 does not implement `LowerHex`). JSON serialization and SHA-256 have no
standard-library implementation. Both dependencies are build-only and MIT / Apache-2.0 licensed;
neither enters browser output.

## D-015: Reactive runtime API and targeted expression updates

**Status: Provisional — Milestone 2 runtime slice**

The first runtime package exports `signal(initialValue)`, `effect(callback)`, `onCleanup`, and
`createOwner`. Signals use explicit `get`, `set`, and `update` operations. Effects execute
synchronously, track dependencies dynamically, and return a disposer. Cleanup callbacks run
before an effect reruns and when it is disposed. Effects created by an active effect are owned by
that effect. The compiler lowers every JSX expression child to a persistent DOM text node updated
by one effect; it does not rerun the component or reconcile a virtual DOM.

The compiler accepts named imports from `@myrid/runtime`, rewrites them to a relative asset import,
and emits the runtime as a separate file. The lifecycle extension in D-017 adds application root
ownership and event-listener disposal without changing this fine-grained update model.

## D-016: JavaScript package workspace and runtime type checking

**Status: Provisional**

Use an npm workspace for first-party JavaScript packages. Keep the runtime as browser ESM with
strict JSDoc checking through TypeScript as a development-only dependency. The Rust compiler and
generated browser output do not depend on the TypeScript package. `npm run typecheck:example` is a
separate validation command; type checking is not integrated into `myrid build` and is not implied
by successful TSX parsing or transformation.

## D-017: Application owner scopes and mounted handles

**Status: Provisional — Milestone 3 lifecycle foundation**

Use an explicit `createOwner` scope for effects, nested scopes, cleanups, and listeners. Disposal
aborts listeners first, disposes children in reverse creation order, and then runs cleanup
callbacks in reverse registration order. It attempts every cleanup and is idempotent. Native
`AbortController` removes owner-scoped event listeners.

The compiler-generated module exports `mountApp(target)` and default-exports the handle for its
automatic `#app` mount. The handle's `dispose()` releases the root owner and removes generated DOM.
Mounting again on the same target disposes the prior Myrid mount. Existing target children are
replaced during mounting and are not restored on disposal. This establishes one application owner;
it does not define general component composition or nested component mount semantics.

This lifecycle milestone precedes project-graph bundling in the roadmap because deterministic
ownership and cleanup are prerequisites for safely adding independently loaded features later.

## D-018: Static project graph and native module output

**Status: Provisional — Milestone 4 foundation**

Represent each reachable source module as a graph node. Static imports and re-exports create edges;
`@myrid/runtime` and `@myrid/router` remain explicit first-party graph dependencies (D-022).
Project-local resolution checks `.ts`, `.tsx`, `.mjs`, and `.js` candidates where appropriate;
explicit `.js` and `.jsx` project specifiers map to TypeScript source equivalents first. Canonical
paths must remain inside the project root. Value-position imports of type-only symbols without the
`type` keyword remain graph edges until export-level analysis is added.

`myrid analyze` follows resolved type-only imports through an analysis-only traversal so declaration
modules are included in project reports. These references do not become browser graph dependencies
or emitted assets.

The initial Milestone 4 boundary resolved only relative paths and named first-party modules.
Milestone 10 decision D-024 extends that boundary with constrained installed browser-ESM package
resolution. This first slice uses exact `exports` keys and `browser`/`import`/`default` conditions,
then (only without `exports`) the root fields `browser` string, `module`, `main`, and `index.mjs` in
that order. It preserves package.json condition order, nested `node_modules`, canonical package
identity, root containment, and native ESM output. Unsupported package formats fail explicitly;
this is not general npm compatibility. The currently tested support matrix is documented in the
README.

Emit one ordinary browser ES module for each reachable source file and preserve import/export
boundaries, including valid cycles. Do not create a concatenated module format or execute modules
inside Myrid. Additional named entries are configured under `[entries]`; the existing `entry` stays
the primary `app` entry used by `index.html`. At this milestone, dynamic imports and route splitting
were future work; Milestone 9 adds constrained literal dynamic imports and lazy route loaders.

The initial version 1 manifest recorded named entries, emitted module relationships, the separate
runtime, and graph analysis for unused source files, duplicate references, shared modules, and
circular groups. Asset names use a deterministic transitive graph fingerprint, while manifest
`sha256` fields identify final emitted bytes. Schema version 2 and its stylesheet fields are
recorded in D-021; later manifest changes are recorded in D-023. Output files from earlier builds
are not deleted automatically because the output directory may contain user-managed files.

## D-019: Component composition, lazy children, reactive properties, and component-local ownership

**Status: Provisional — Milestone 5 foundation**

Components are ordinary TypeScript/TSX functions returning a single DOM `Node`. No virtual DOM,
hook runtime, or React compatibility layer is introduced. The compiler lowers JSX across all
reachable `.tsx` modules directly to `@myrid/runtime` calls before running Oxc's TypeScript
transformer (`JsxOptions::disable()`, `SemanticBuilder::with_enum_eval(true)`), ensuring component
value imports are never pruned as unused type imports and all TypeScript annotations (`interface`,
`type`, `enum`, `as`, `satisfies`, typed parameters, destructuring) are stripped cleanly.

- **Invocation and ownership**: Every nested component call lowers to
  `renderComponent(Component, props)`, creating a fresh child `createOwner` scope attached to the
  active owner (with `activeObserver = null` so setup-time signal reads do not subscribe parent
  effects). Root mounting uses `mount(Component, target, props)` with per-target `WeakMap`
  replacement and idempotent `dispose()`. Thrown errors or non-`Node` return values trigger
  immediate disposal of partial component work before propagating.
- **Properties**: Each invocation passes a fresh plain `props` object for isolation. Signals passed
  as props are **never** auto-unwrapped; receiving components subscribe explicitly via
  `props.sig.get()`. Dynamic intrinsic element attributes update directly via `effect` + `setProp`;
  event listeners register once via `listen` (supporting owner scopes and effect scopes via local
  `AbortController`) and ignore nullish optional handlers.
- **Default children**: JSX children passed to a component lower to an opaque, symbol-branded lazy
  `ChildContent` callback (`createChildren((parent) => ...)`). Children execute only when inserted
  by the receiving component via `insert`, inside a child owner scope attached to that slot's
  effect, building into a `DocumentFragment` before inserting before a persistent empty `Text`
  marker node. Plain callback functions in child position are never executed as renderers.
  `insert` also recursively mounts arrays of `MyridChildren` (and disposes all owned
  `ChildContent` scopes inside them) so runtime behavior matches the public TypeScript type.
- **Module boundaries**: Reusable `.tsx` component modules support named and default exports and
  never auto-mount when imported. Any `.tsx` module containing JSX automatically receives a
  compiler-generated `@myrid/runtime` dependency edge. Only the primary `app` entry emits
  `mountApp(target)` and `export default mountApp()` (so `export default` is reserved in the
  primary entry).
- **Deferred**: Named slots, JSX fragments, multi-root components, and keyed list reconciliation
  remain future work. SPA routing is defined separately in D-022.

## D-020: Codebase size governance and AI navigation protocol

**Status: Settled — Milestone 6 maintainability baseline**

Maintain a centralized physical line-count policy in `scripts/file-size-policy.json` enforced by a
zero-dependency Node.js checker (`scripts/check-file-sizes.mjs`, invoked via
`npm run check:file-sizes`). Thresholds apply to tracked and non-ignored untracked files across
eight categories (Rust, TypeScript/JavaScript, Python, type-only files, tests, Markdown docs,
agent instructions, and configuration), excluding generated outputs, lockfiles, and binaries.

Warnings prompt an architectural assessment without forcing arbitrary splits; hard limits fail the
checker unless covered by an explicit, justified, upper-bounded entry in `exceptions`. Keep
detailed conventions in `docs/engineering/FILE_SIZE_POLICY.md` and
`docs/engineering/CODE_ORGANIZATION.md` so `AGENTS.md` stays concise with a targeted repository
navigation protocol.

## D-021: Rust CSS compiler and static stylesheet delivery

**Status: Provisional — Milestone 7**

Use `lightningcss` `1.0.0-alpha.72` for standards-based CSS parsing, nesting, CSS Modules,
minification, dependency analysis, and serialization. It is a Rust-native compiler library with no
browser runtime cost. Disable its default features to avoid bundler, Node.js, and source-map
features that this milestone does not use. The crate is MPL-2.0 licensed; keep the [license
text](../licenses/MPL-2.0.md) with the repository. This alpha is a deliberate tradeoff for its integrated CSS Modules and
dependency analysis; revisit the pinned version and API stability before a public release.

Global `.css` imports are side effects. CSS Module `.module.css` imports require one default JS
binding. Local class names use the full hex encoding of their normalized project-relative module
ID plus the local name, an injective and deterministic prefix shared by CSS selectors and exported
mapping values. The generated mapping is an ordinary ESM module with a frozen null-prototype object.
CSS Modules `composes` and named exports are deferred.

The compiler retains CSS `@import` as a reference to a separately hashed stylesheet, records that
edge in the manifest, and rejects cycles. Root stylesheet links follow depth-first module import
order and are deduplicated per entrypoint. Relative `url()` assets resolve from the stylesheet,
must stay inside the project root after canonicalization, and are copied under content hashes;
data and HTTP(S) URLs remain unchanged. At Milestone 7, schema version 2 added entrypoint stylesheet
lists and stylesheet/media records; Milestone 9's schema version 4 additions are described in D-023.
Manifest consumers must check the version before reading version-specific fields.
Development mode prints readable CSS, while production mode minifies before hashing.

## D-022: First-party SPA router and constrained static fallback

**Status: Settled — Milestone 8**

Keep routing in the separately maintained browser package `@myrid/router`. Add one explicit
compiler-resolved graph node and one content-hashed ESM asset when an application imports it; the
router depends on the existing `@myrid/runtime` asset. This is not general npm package resolution,
and the Milestone 8 implementation used statically imported route modules. Milestone 9 extends the
router with optional lazy loaders while retaining the same package boundary.

Routes use root-relative static or `:parameter` patterns with exact segment counts. More literal
segments take precedence; overlapping equal-precedence patterns are rejected. `RouterView` owns
only the active route subtree and stages a route in a fresh owner before committing history and
DOM replacement. A failed render disposes staged work and preserves the current view. Native
anchors, `pushState`, `replaceState`, and `popstate` provide navigation; the application shell
remains mounted. The Milestone 8 router itself uses an ordinary module record and dependency edge;
Milestone 9 separately extends the manifest for dynamic dependencies and direct stylesheet
associations.

Static deployment examples must reserve asset, API, and WebSocket namespaces before the document
fallback. Only GET/HEAD document requests that accept HTML may receive `index.html`; missing assets
must remain 404 responses. Revalidate the shell and manifest, allow immutable caching for hashed
assets, and do not mark unhashed files immutable. The FastAPI code is a deployment example, not an
official integration package.

## D-023: Direct module stylesheet relationships in the manifest

**Status: Settled — Milestone 9 manifest contract**

Manifest schema version 4 adds an ordered `stylesheets` list of direct static stylesheet source IDs
to each module. This records which module imported each global stylesheet and identifies the CSS
asset associated with each CSS Module mapping dependency. Keep the list direct: derive a lazy
module's stylesheet closure by walking its static `dependencies`, collecting each module's
`stylesheets`, and following stylesheet `imports`. Do not serialize a second transitive lazy
stylesheet closure. Version 3 manifests do not record direct module-to-global-stylesheet edges;
consumers must accept schema version 4 to rely on these associations.

## D-024: Package and application-toolchain dependency order

**Status: Settled for Milestone 10 sequencing; implementation details remain provisional**

General browser-package resolution is a prerequisite for a useful application bootstrap: generated
projects need a normal installable dependency and builds need to include only its reachable browser
module closure. Project initialization and checking should follow once that package graph has a
stable support contract. A development server, watching, and preview depend on both build output and
project conventions, so they follow the initial bootstrap/check slice.

Milestone 10 therefore prioritizes package resolution, application dependency documentation and
example coverage, then `init`/`check`, then `dev`/watch/preview. It does not include Tailwind,
browser networking packages, FastAPI/OpenAPI integration, or Wasm tooling. The proposed later order
is Tailwind on the existing CSS pipeline; optional client and realtime packages; optional FastAPI
and OpenAPI tooling; then Wasm package/build integration and editor/release tooling as justified.

The compiler consumes the already-installed dependency tree and never contacts a package registry.
The first package format contract is deliberately narrow and must be documented and tested before
general npm compatibility is claimed. Existing first-party package manifests remain private; public
publication policy is a separate maintainer decision.

`myrid init` therefore embeds the repository's current runtime source, declarations, and license
notice into `vendor/myrid-runtime`, with an explicit `file:` runtime dependency. This lets a new
project install and type-check without publishing the private package. The router is omitted unless
the application needs it. The vendored runtime is a snapshot from the CLI version used to initialize
the project; updating it remains an explicit project dependency change.

The initial Rust development loop polls reachable source inputs and reruns the full compiler.
Current compiler APIs do not preserve reusable graph/transform state, so no incremental build claim
is made. The dev server performs full-page reloads after successful rebuilds. `preview` serves only
existing schema version 4 output and obtains its public base from the build manifest, preserving the
deployment path used by that build.

## D-025: Five-package frontend ownership and compiler embedding

**Status: Settled for the current alpha implementation; package APIs remain provisional**

Keep the browser-facing ecosystem to `@myrid/runtime`, `@myrid/router`, `@myrid/client`,
`@myrid/realtime`, and `@myrid/ui`. Runtime owns fine-grained state and lifecycle; router owns
navigation; client owns HTTP; realtime owns WebSocket and Server-Sent Events; UI owns reusable
interface components and styles. These packages use native browser APIs and depend downward on the
runtime where lifecycle integration is needed.

The Rust compiler recognizes these five package roots explicitly. It embeds their source at
compiler build time, resolves package-internal relative imports, emits reachable native ESM modules
under content hashes, and routes `@myrid/ui/styles.css` through the existing CSS compiler. This
keeps generated applications independent of a Myrid source checkout while avoiding general npm
resolution changes. Package manifests remain private pending a separate publication decision.

The runtime provides resources, local `ResourceBoundary` fallbacks, and error boundaries, but not a
global async render barrier. Applications keep unrelated regions synchronous and render each
resource's pending/error states locally. The router resolves nested route guards and data loaders
before replacing only the active route subtree; it does not delay the application shell.
Implementation status and test evidence are tracked in [`FRAMEWORK_COMPLETENESS.md`](FRAMEWORK_COMPLETENESS.md).

## D-026: Conservative declaration graph and initializer purity

**Status: Settled for the first tree-shaking implementation**

Run export and declaration analysis against the compiler's final emitted JavaScript so compiler
injected JSX helpers, lazy stylesheet loaders, and preload imports participate in reachability.
Resolve local exports, re-exports, star exports, namespace exports, and cycles into an explicit
declaration dependency graph. A module or declaration with unknown top-level evaluation is retained.

The initial known-pure initializer list is intentionally narrow: zero-argument `new Set()`,
`new Map()`, and `new WeakMap()`, plus `Symbol("literal")`. Oxc semantic resolution must establish
that each name is unshadowed. Other constructors, calls, property reads, class evaluation,
destructuring, and unsupported syntax remain effectful or unknown until separately proven safe.
These rules assume standard, unmodified language intrinsics and do not treat user-defined globals
as pure.

Production builds use the declaration graph to remove unused project and package declarations,
export bindings, and modules. Entry modules, dynamic-import targets, used exports, and modules with
effectful or unknown evaluation remain. The analyzer and `myrid check` inspect the complete lowered
graph before shaking, including compiler-injected JSX, lazy-style, and preload imports; `myrid build`
shakes that same lowered output before writing assets and the manifest.

The pre-optimization production baseline, built from isolated project copies on 2026-12-27, is:

| Project | JavaScript modules | JavaScript bytes | CSS files | CSS bytes |
| --- | ---: | ---: | ---: | ---: |
| `site/myrid` | 54 (including runtime) | 182,745 | 7 | 14,293 |
| Button-only `@myrid/ui` fixture | 34 | 115,836 | 0 | 0 |

The site baseline has 61 emitted JS/CSS files and 197,038 total JS/CSS bytes. The fixture imports
only `Button` from `@myrid/ui`; its full pre-optimization graph is the comparison point for
first-party package shaking.

## Open questions to resolve with working examples

1. Named slots, fragments, multi-root components, and keyed list reconciliation.
2. Whether to keep Oxc as the long-term parser/code-generation dependency as its API evolves.
3. CSS Module composition, global selectors, and utility-class strategy.
4. Route declaration and chunk-boundary controls.
5. Source-map format and generated-code inspection experience.
6. Supported browser baseline and required fallback behavior.
7. Whether SSR/static pre-rendering is worth adding after the client-side architecture is proven.
