# Myrid architecture (proposed)

This document records the intended architecture. It is not a claim that these systems have already been implemented.

## 1. Product shape

Myrid is a compiler-first UI framework. Application authors write modern TypeScript and standard TSX. A Rust toolchain analyzes the project and emits ordinary browser assets: HTML, CSS, JavaScript ES modules, and a manifest.

The frontend is a static-first single-page application. The backend is optional and independent. FastAPI is the first planned official backend integration, not a runtime requirement.

## 2. High-level pipeline

```text
TypeScript / TSX / CSS / project configuration
                    |
                    v
             Project discovery
                    |
                    v
           Parse and semantic analysis
                    |
                    v
       Intermediate representation (IR)
                    |
                    v
              Optimization passes
                    |
                    v
            Dependency graph / planner
                    |
                    v
             Chunk and asset planner
                    |
                    v
          JavaScript / CSS / HTML output
                    |
                    v
     dist/index.html + dist/assets/* + manifest
```

### Compiler responsibilities

The Rust compiler should own project discovery, parsing, framework-specific JSX lowering, semantic checks that belong to Myrid, IR construction, safe optimization passes, dependency analysis, chunk planning, asset naming, manifest generation, diagnostics, and CLI orchestration.

Type-checking is distinct from syntax transformation. Prefer TypeScript's own type-checking tooling instead of attempting to recreate the complete TypeScript type system in Rust. The compiler may invoke or integrate with an appropriate TypeScript checker as a separate stage.

Evaluate existing Rust parser/tooling projects before implementing parsers. Oxc is one candidate to investigate; verify the current versions, API stability, TSX support, licensing, and maintenance before selecting it.

### Intermediate representation

The IR should be an explicit boundary between parsing/analysis and output generation. It should represent only the information needed for Myrid's transformations and planning. Keep it versionable and testable. Do not turn it into a custom browser bytecode or VM instruction set as an initial goal.

### Optimization

Each optimization should be a discrete, testable pass with documented preconditions and semantic guarantees. Candidate passes include constant folding, dead-code elimination, import/export tree shaking, safe inlining, duplicate dependency elimination, static DOM construction, reactive dependency simplification, and output minification.

The compiler must preserve observable program behavior. It must not promise to eliminate recursion or rewrite arbitrary control flow when equivalence cannot be proven. Generate optimization reports that distinguish source-level changes, generated-code transformations, and compression results.

## 3. Component and language model

- Use `.ts` for ordinary TypeScript and `.tsx` for components.
- Use the standard TypeScript JSX grammar. Do not invent a new extension or XML language.
- Myrid defines its own JSX type declarations, component rules, runtime contracts, and JSX lowering.
- Do not import React, generate React calls/elements, depend on React, or claim React compatibility.
- Keep the developer-facing syntax ergonomic: component functions, properties, nested children, event bindings, and reactive state should be coherent and documented.
- Finalize exact component semantics through small examples and tests before broadening the language surface.

## 4. Browser runtime

The browser runtime should be small, first-party JavaScript/TypeScript and use native browser APIs. Its intended responsibilities are reactive primitives, dependency tracking, DOM insertion/update/removal, event binding, lifecycle/cleanup, route transitions, module loading coordination, and error reporting.

The initial rendering strategy is fine-grained reactivity and targeted DOM operations, not mandatory virtual-DOM tree reconciliation. Static DOM should be created efficiently and reused. Dynamic expressions should update only the affected nodes where practical.

### Implemented runtime slice

`packages/myrid-runtime` is an independent ESM package with `signal`, `effect`, `onCleanup`, and
`createOwner` exports. A signal exposes `get`, `set`, and `update`. Effects run synchronously, track
reads made during their current run, refresh dependencies on rerun, and return a disposer. Owner
scopes own effects, nested scopes, cleanup callbacks, and event listeners. Effects and scopes
created inside an effect are owned by that effect; work created in an owner callback or `run` is
owned by the scope.

Disposal aborts owned event listeners first, recursively disposes children in reverse creation
order, then runs cleanup callbacks in reverse registration order. Cleanup failures are collected
while remaining callbacks still run. Disposing an owner or effect is idempotent, and disposed
effects no longer run.

The compiler resolves `@myrid/runtime` to a separate first-party runtime module. Project-local
static imports and re-exports are resolved within the configured project root and emitted as native
ES module references. Every reachable source module is emitted once, so shared dependencies are not
copied into each entry. The compiler does not flatten modules into a custom bundle. The primary TSX
entry exports `mountApp(target)` and default-exports the handle for its automatic `#app` mount. The
mount creates a root owner, and generated event listeners register with that scope. Disposing the
mounted handle releases listeners and effects and removes the generated root. A second mount on the
same target disposes the previous Myrid mount first.

Every JSX expression child gets one text node and one effect. The node is inserted once and
subsequent effect runs set its `data`; the component body and parent DOM elements are not rebuilt.

This is application-level ownership, not general component composition. It does not add independent
component instances, props, or declarative child semantics. The mount replaces existing children
of its target; disposing it removes its generated root and does not restore replaced content.

Never require Node.js APIs in browser runtime packages.

## 5. Static SPA output and module delivery

A production build should be deployable as static files without a framework-specific application server. A representative output layout is:

```text
dist/
├── index.html
├── manifest.json
└── assets/
    ├── runtime.<sha256>.js
    ├── app.<sha256>.js
    ├── entries/
    │   └── admin.<sha256>.js
    └── modules/
        └── src/shared.ts.<sha256>.js
```

Myrid currently keeps one output module per reachable TypeScript source file. `app` is the primary
HTML entry; optional named entries are emitted under `assets/entries/`. Other source modules retain
their project-relative path below `assets/modules/`. The first-party runtime has its own asset.
Names include deterministic SHA-256 graph fingerprints: a dependency change updates the fingerprint
of modules that depend on it, and all members of a circular dependency group share that group's
fingerprint input. The manifest's `sha256` fields hash the final emitted bytes. These files are
ordinary JavaScript ES modules and rely on the browser's native module loader for caching and cycle
semantics.

The version 1 manifest is deliberately small:

| Field | Contents |
| --- | --- |
| `schema_version` | Integer schema version, currently `1`. |
| `entrypoints` | Name to `{ module, file }` mapping. The `app` entry is referenced from `index.html`. |
| `modules` | Source ID, output file, final-byte SHA-256, dependencies, re-exports, entry names, and a `shared` flag. |
| `runtime` | `{ file, sha256 }` for the independent first-party runtime, or `null`. |
| `analysis` | `unused_modules`, `duplicate_dependencies`, and `circular_dependencies`. |

Source IDs are normalized paths relative to the project root. The runtime dependency uses the ID
`@myrid/runtime`. The build leaves unrelated files in the output directory, including old assets
from a prior layout; a clean deployment should publish only current manifest assets or build into a
fresh output directory.

The resolver supports explicit `.ts` and `.tsx` paths, extensionless `.ts` then `.tsx`, and index
resolution in the order `index.ts` then `index.tsx`. Explicit `.js` specifiers resolve to `.ts` then
`.tsx` source files, and `.jsx` specifiers resolve to `.tsx`. Only relative project imports and
`@myrid/runtime` are supported. Imports that leave the configured project root, including through a
symlink, fail with a source-located diagnostic. Package resolution and dynamic imports are not
implemented. Type-only imports are stripped by Oxc and do not become browser graph edges, but local
type-only paths are still checked against the project root.

Additional named entries can be declared alongside the primary `entry` in `myrid.toml`. The HTML
shell loads only `app`; other entries are independent ESM entry files available through the
manifest. The build reports modules reachable from multiple runtime entries as shared. It lists
source files that are not reachable from any runtime entry (type-only imports do not count) but
does not tree-shake exports inside a reachable module. Valid static cycles remain intact and are listed as strongly connected groups in
`analysis.circular_dependencies`.

Initial delivery modes may include:

- `eager`: load the shell, entry, and high-confidence shared dependencies early; optionally prefetch likely next modules.
- `progressive`: load only the shell and modules required for the current route or interaction; fetch other chunks on demand.
- `hybrid`: combine an efficient initial path with route/feature-level lazy loading and prefetching.

Do not assume that more or smaller chunks are always better. Account for round-trip latency, bandwidth, cache hits, dependency reuse, chunk size, request overhead, and expected navigation. Network Information API support is not universal; all adaptive logic needs capability detection and a reliable fallback. Start with correct static ES-module loading before adding adaptive heuristics.

The HTML shell should revalidate so it can point to the latest entry asset. Long-lived immutable
caching is suitable for versioned hashed assets. The build manifest describes emitted files,
dependencies, graph sharing, and final-byte hashes so hosting integrations can serve and invalidate
them correctly.

A missing asset must return a real 404, not the SPA HTML fallback.

## 6. Styling

Support ordinary CSS as a foundation. Keep CSS parsing, transformation, extraction, scoping, and utility-class features as explicit stages. A Tailwind-like utility system and CSS debugging/inspection tools are goals to explore, not prerequisites for the first compiler milestone.

The development experience should eventually explain where a style came from, which selector or utility contributed it, and which compiled stylesheet contains it.

## 7. Browser communication

Provide first-party, typed abstractions over native browser APIs:

- HTTP requests: `fetch`.
- Bidirectional realtime: `WebSocket`.
- Server-sent events: `EventSource`.
- Upload/download streaming: Fetch request/response streams and native readable streams.

The communication layer should eventually support typed request/response contracts, cancellation, timeouts, consistent errors, authentication hooks, upload/download progress where browser APIs permit it, retries only when safe, and explicit WebSocket reconnection policies.

Do not add Axios by default. Avoid building a custom HTTP protocol or reimplementing the browser networking stack.

## 8. Backend and FastAPI integration

The compiler and browser runtime must not depend on FastAPI. The planned FastAPI integration is a separately installable Python package that can:

- Mount or serve the compiled static output.
- Provide an explicit SPA fallback for application-navigation routes.
- Leave API paths and WebSocket paths under the application's control.
- Optionally consume FastAPI's OpenAPI schema to generate typed frontend API declarations.
- Provide development-mode integration where appropriate.

A deployment should be equally possible behind a CDN, Nginx, object storage/static hosting, or another backend. The FastAPI integration is a convenience and a typed integration surface, not a requirement.

Suggested route partition for examples: `/assets/*` for static assets, `/api/*` for HTTP APIs, `/ws/*` for WebSockets, and other known application-navigation paths for the SPA shell. This is a convention for examples, not a hard-coded rule imposed on all deployments.

## 9. Developer tools

Planned tools include:

- Rust CLI for initialization, development server, build, preview, and analysis.
- File watcher and incremental rebuilds.
- Development diagnostics with source locations.
- Release-like preview mode with source maps and inspectable generated output.
- Optimization reports and original-to-generated source inspection.
- CSS/style inspector and source mapping.
- VS Code extension for commands, diagnostics, snippets, project configuration, previews, and eventually an LSP.
- Rust-based formatter/linter when framework-specific rules justify them.

Use TypeScript/TSX language support already provided by VS Code and TypeScript. Add Myrid-specific editor support rather than duplicating generic TypeScript language features.

## 10. Security and trust boundaries

- Obfuscation is optional and is not a security boundary. Browser-delivered code can be retrieved and inspected.
- Never ship secrets, private credentials, authorization decisions, or trusted business logic to the browser.
- Static files are public unless the hosting layer explicitly protects them; filenames and folder names do not confer access control.
- Validate data on the server even if the frontend uses generated types.
- Treat HTML injection, URL handling, authentication, WebSocket origins, CORS, and asset path resolution as explicit security concerns.
- Keep third-party dependencies small, audited, and accompanied by license notices.

## 11. Non-goals for the first vertical slice

Do not initially implement SSR, a custom bytecode VM, a JavaScript engine, a custom TypeScript type checker, a custom network protocol, automatic obfuscation, a complete design system, adaptive network heuristics, or a full language server. Prove a small end-to-end client-side application first.
