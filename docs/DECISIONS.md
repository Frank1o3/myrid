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

**Status: Provisional**

Prefer signals/reactive dependencies and targeted DOM updates over mandatory virtual-DOM reconciliation. Finalize exact APIs through a small tested example.

## D-005: Static-first SPA deployment

**Status: Settled**

A production build is a static directory containing an HTML shell, hashed assets, independent modules/chunks, styles, and a manifest. Client-side navigation should not require a new HTML document for every route.

## D-006: Module delivery modes

**Status: Provisional**

Plan for eager, progressive, and hybrid delivery. Begin with native ES modules, dynamic imports, and correct caching. Adaptive behavior must use measurable criteria and gracefully handle browsers without network-information APIs.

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

The Oxc Rust crates are MIT licensed and support TSX parsing. This release requires Rust 1.98, so
the workspace declares `rust-version = "1.98"` instead of leaving that dependency requirement
implicit. The parser, visitor, semantic builder, transformer, and code generator are compiled into
the Rust CLI; they add no browser runtime dependency. The transformer increases compiler build work
and is used only for TypeScript syntax removal and static syntax diagnostics. Revisit the version
and MSRV together if a later Oxc release or a different parser changes compatibility or maintenance
trade-offs.

Use Serde 1.0 with TOML 1.2.3 to deserialize the small local project configuration into a typed
structure. The standard library has no TOML parser. Both crates are MIT / Apache-2.0 licensed and
remain build-time dependencies; they are not included in generated browser assets. Oxc's related
Rust crates are MIT licensed and increase compiler build work, but likewise add no browser runtime
weight.

Use Serde JSON for deterministic manifest serialization and SHA-2 0.10 for SHA-256 asset and
manifest fingerprints. JSON serialization and SHA-256 have no standard-library implementation.
Both dependencies are build-only and MIT / Apache-2.0 licensed; neither enters browser output.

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

Represent each reachable local `.ts` or `.tsx` file as a graph module. Static imports and
re-exports create edges; `@myrid/runtime` is a separate first-party graph dependency. Resolve only
relative project paths plus the runtime specifier. Extensionless resolution checks `.ts`, `.tsx`,
`index.ts`, then `index.tsx`; explicit `.js` and `.jsx` map to TypeScript source equivalents.
Canonical paths must remain inside the project root. Do not add npm package resolution in this
milestone.

Emit one ordinary browser ES module for each reachable source file and preserve import/export
boundaries, including valid cycles. Do not create a concatenated module format or execute modules
inside Myrid. Additional named entries are configured under `[entries]`; the existing `entry` stays
the primary `app` entry used by `index.html`. Dynamic imports and route splitting remain future work.

The version 1 manifest records named entries, emitted module relationships, the separate runtime,
and graph analysis for unused source files, duplicate references, shared modules, and circular
groups. Asset names use a deterministic transitive graph fingerprint, while manifest `sha256`
fields identify the final emitted bytes. Output files from earlier builds are not deleted
automatically because the output directory may contain user-managed files.

## Open questions to resolve with working examples

1. General component composition and component-local ownership semantics.
2. Broader JSX transform strategy and TSX subset beyond the initial compiler proof.
3. Whether to keep Oxc as the long-term parser/code-generation dependency as its API evolves.
4. CSS scoping and utility-class strategy.
5. Route declaration and chunk-boundary controls.
6. Source-map format and generated-code inspection experience.
7. Supported browser baseline and required fallback behavior.
8. Whether SSR/static pre-rendering is worth adding after the client-side architecture is proven.
