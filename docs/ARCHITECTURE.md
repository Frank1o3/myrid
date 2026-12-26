# Myrid architecture

This document records the intended boundaries and implemented vertical slices. Later roadmap
milestones remain plans unless marked implemented.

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

Type-checking is distinct from syntax transformation. The Rust compiler performs graph, CSS, and
framework validation; `myrid check` runs TypeScript with `--noEmit` when a root `tsconfig.json` is
present. Without that config, it reports that type checking was skipped. It does not recreate the
complete TypeScript type system in Rust.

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

The browser runtime should be small, first-party JavaScript/TypeScript and use native browser APIs.
Its responsibilities include reactive primitives, dependency tracking, DOM insertion/update/removal,
event binding, and lifecycle cleanup. Routing is kept in the separate `@myrid/router` package,
which builds on runtime owner scopes.

The initial rendering strategy is fine-grained reactivity and targeted DOM operations, not mandatory virtual-DOM tree reconciliation. Static DOM should be created efficiently and reused. Dynamic expressions should update only the affected nodes where practical.

### Implemented runtime slice

`packages/myrid-runtime` is an independent ESM package exporting `signal`, `effect`, `onCleanup`,
`createOwner`, `createChildren`, `mount`, `renderComponent`, `listen`, `setProp`, and `insert`. A
signal exposes `get`, `set`, and `update`. Effects run synchronously, track reads made during their
current run, refresh dependencies on rerun, and return a disposer. Owner scopes own effects, nested
scopes, cleanup callbacks, and event listeners. Effects and scopes created inside an effect are
owned by that effect; work created in an owner callback, `run`, or component invocation is owned
by that scope.

Disposal aborts owned event listeners first, recursively disposes children in reverse creation
order, then runs cleanup callbacks in reverse registration order. Cleanup failures are collected
while remaining callbacks still run. Disposing an owner, effect, or mounted handle is idempotent,
and disposed effects no longer run.

`mount(Component, target, props)` creates an independent root owner scope, runs `Component(props)`,
validates that it returns a DOM `Node`, replaces `target`'s children, and registers root removal on
cleanup. Mounting again on the same target disposes the prior Myrid mount first. Disposing one
mounted handle does not affect unrelated mounts.

`renderComponent(Component, props)` runs a nested component inside a fresh child `createOwner`
scope attached to the active owner (with `activeObserver = null` so reads during component setup do
not subscribe a parent effect). If setup throws or returns a non-`Node`, `createOwner` disposes all
partial work created before the error and propagates the error.

Default JSX children passed to a component are wrapped in an opaque `ChildContent` object via
`createChildren((parent) => ...)`, branded with a module-private `Symbol` so plain callback
functions in child position are never invoked as renderers. Child content is lazy: it executes only
when inserted via `insert`, inside a child owner scope attached to the receiving slot's effect,
building into a `DocumentFragment` before moving nodes into the DOM so failures cannot leave partial
DOM behind.

`insert(parent, getter)` maintains one persistent empty `Text` marker node: primitive values mutate
`marker.data` directly in place, `null`/`undefined`/booleans clear text, and `ChildContent`, DOM
`Node`, or nested array values (matching `MyridChildren`) mount before `marker` and are
disposed/removed before reruns and on unmount.
`setProp(element, name, value)` updates dynamic attributes and live properties (`value`, `checked`,
`disabled`, `hidden`, `required`, `multiple`, `selected`, `readOnly`) directly via `effect`.
`listen(target, type, listener, options)` attaches an owner-scoped (or effect-scoped via a local
`AbortController`) event listener once per mount and ignores nullish optional handlers.

Signals passed as component props are not automatically unwrapped: passing the signal object lets
the receiver subscribe explicitly through `props.foo.get()`. Named slots, fragments, multi-root
components, and keyed list reconciliation remain future work.

The compiler resolves `@myrid/runtime` to a separate first-party runtime module. Project-local
static imports and re-exports are resolved within the configured project root and emitted as native
ES module references. Every reachable source module is emitted once, so shared dependencies are not
copied into each entry. All JSX-bearing `.tsx` modules are lowered to direct DOM/component calls and
automatically gain a compiler-generated `@myrid/runtime` dependency edge. Only the primary `app`
entry exports `mountApp(target)` and auto-mounts on `#app`; reusable component modules never
auto-mount when imported.

`packages/myrid-router` provides `@myrid/router`, which the compiler resolves as a second explicit
first-party package. A router import produces one graph node and one hashed `assets/router.*.js`
asset per build, with a normal dependency on the runtime asset. The package uses native History API
and URL primitives, keeps `RouterView`'s host mounted, and gives the active route subtree an
independent runtime owner. Routes may use literal native dynamic imports through loader functions.

The compiler also resolves a constrained set of installed browser ESM packages from ancestor
`node_modules` directories. It supports bare specifiers, exact package subpaths, exact `exports`
keys, the `browser`, `import`, and `default` export conditions, nested dependencies, literal
dynamic imports, and root `browser` string / `module` / `main` fallback in that order (then
`index.mjs`). Package targets are limited to `.mjs`, `.js`, and extensionless `.mjs`/`.js`
probing. `main` and plain `default` `.js` targets require `type: module`. Declared CommonJS
packages and ambiguous legacy `.js` entries fail with actionable diagnostics; targeted syntax
checks also reject `require`, `module.require`, and common `exports` mutation patterns in modules
selected as ESM. These checks do not constitute a complete CommonJS parser or interop layer. Node
built-ins, malformed manifests, blocked exports, unsupported target formats, and package paths
outside the project are also rejected. Type-only `types` targets are validated but never emitted.
Package-relative CSS imports and media URLs use the existing CSS pipeline. Installed packages are
build inputs only; only reachable modules and assets enter `dist`.

This is not general npm or package-manager compatibility. Export patterns and arrays, `#` package
self-references, object-valued `browser` maps, JSON modules, and CommonJS are not supported. A real
`nanoid@5.1.5` install/build smoke test passed under npm 12.2.3, Yarn Classic 1.22.22, and pnpm
12.31.0 on Node 26.15.0; the pnpm virtual-store output resolved and no raw `node_modules` tree was
emitted. This covers one browser-ESM dependency and does not establish broad manager compatibility.
Workspace symlinks are supported only when their canonical target stays within the project root.
The compiler does not contact a registry or read lockfiles. See the support matrix in the README and
the sequencing decision in D-024.

Never require Node.js APIs in browser runtime packages.

## 5. Static SPA output and module delivery

A production build should be deployable as static files without a framework-specific application server. A representative output layout is:

```text
dist/
├── index.html
├── manifest.json
└── assets/
    ├── runtime.<sha256>.js
    ├── router.<sha256>.js      # when @myrid/router is imported
    ├── app.<sha256>.js
    ├── entries/
    │   └── admin.<sha256>.js
    └── modules/
        └── src/shared.ts.<sha256>.js
```

Myrid keeps one output module per reachable project TypeScript/TSX file and per supported npm ESM
file. `app` is the primary HTML entry; optional named entries are emitted under `assets/entries/`.
Other source modules retain their project-relative path below `assets/modules/`, including reachable
package files. The first-party runtime has its own asset.
Names include deterministic SHA-256 graph fingerprints: a dependency change updates the fingerprint
of modules that depend on it, and all members of a circular dependency group share that group's
fingerprint input. The manifest's `sha256` fields hash the final emitted bytes. These files are
ordinary JavaScript ES modules and rely on the browser's native module loader for caching and cycle
semantics.

Schema version 4 extends version 3 with direct stylesheet relationships while retaining the
delivery settings and dynamic dependency relationships:

| Field | Contents |
| --- | --- |
| `schema_version` | Integer schema version, currently `4`. |
| `entrypoints` | Name to `{ module, file, stylesheets }` mapping. The `app` entry and its ordered static root CSS files are referenced from `index.html`. |
| `modules` | Project TypeScript, supported npm ESM, and CSS mapping module IDs, output file, final-byte SHA-256, static `dependencies`, `dynamic_dependencies`, ordered direct stylesheet source IDs, re-exports, entry names, and a `shared` flag. |
| `stylesheets` | Source ID, hashed CSS file and SHA-256, module flag/mapping ID, CSS `@import` IDs, copied `url()` assets, and configured entries that load each stylesheet statically. |
| `runtime` | `{ file, sha256 }` for the independent first-party runtime, or `null`. |
| `base`, `delivery` | Normalized public asset base and selected global delivery mode. |
| `analysis` | `unused_modules`, `duplicate_dependencies`, and `circular_dependencies`. |

Source IDs are normalized paths relative to the project root. The runtime and router dependencies
use the IDs `@myrid/runtime` and `@myrid/router`. The build leaves unrelated files in the output directory, including old assets
from a prior layout; a clean deployment should publish only current manifest assets or build into a
fresh output directory.

`[build].base` is a normalized origin-relative public asset prefix, defaulting to `/`. Generated
HTML links and preload URLs, manifest asset paths, and rewritten CSS media URLs use this prefix;
module-to-module ESM imports remain relative. The base rejects traversal, query, and fragment
segments, and generated HTML attribute values are escaped. A subpath deployment must configure the
same prefix on its static host.

The resolver supports explicit `.ts` and `.tsx` paths, extensionless `.ts` then `.tsx`, and index
resolution in the order `index.ts` then `index.tsx`. Trailing-slash specifiers (such as `./dir/`)
resolve only to index files and never fall back to a sibling file. Explicit `.js` specifiers
resolve to `.ts` then `.tsx` source files, and `.jsx` specifiers resolve to `.tsx`. Only relative
project imports and the explicit first-party specifiers `@myrid/runtime` and `@myrid/router` are
supported. Imports that leave the configured project root,
including through a symlink, fail with a source-located diagnostic. Package resolution is not
implemented. Literal relative dynamic imports remain native `import()` expressions and have
separate graph edges. Variable dynamic imports receive source-located diagnostics. Type-only imports are stripped by Oxc and do not become browser graph
edges, but local type-only paths are still checked against the project root. Imports of type-only
symbols without the `type` keyword remain graph edges until export-level analysis is added.

Additional named entries can be declared alongside the primary `entry` in `myrid.toml`. The HTML
shell loads only `app`; other entries are independent ESM entry files available through the
manifest. The build reports modules reachable from multiple runtime entries as shared. It lists
source files that are not reachable from any runtime entry (type-only imports do not count) but
does not tree-shake exports inside a reachable module. Valid static cycles remain intact and are listed as strongly connected groups in
`analysis.circular_dependencies`.

Delivery modes are selected globally in `[build]`:

- `eager`: schedule native `modulepreload` for known lazy module closures after the entry module runs.
- `progressive`: leave dynamic imports for use-time loading.
- `adaptive` (default): use available data-saving, online, effective-type, RTT, and downlink signals.

The current internal heuristic disables preloads for save-data, offline, slow-2g/2g, RTT above
500 ms, or downlink below 1.5 Mbps. Missing connection information falls back to progressive
behavior. Preloading uses native links and does not evaluate lazy modules. Browser connection
signals are not universally supported; no network probe or backend is required.

The HTML shell should revalidate so it can point to the latest entry asset. Long-lived immutable
caching is suitable for versioned hashed assets. The build manifest describes emitted files,
dependencies, graph sharing, and final-byte hashes so hosting integrations can serve and invalidate
them correctly.

A missing asset must return a real 404, not the SPA HTML fallback.

## 6. Styling

`crates/myrid-compiler/src/css/` owns CSS parsing/transformation, CSS Module mapping generation,
path-safe asset resolution, and CSS output assembly. The project graph recognizes side-effect
`.css` imports and default imports from `.module.css`; global style imports are removed from emitted
JavaScript, while CSS Module imports resolve to small native ES modules that export a frozen mapping.
The browser runtime has no styling dependency.

Lightning CSS handles standard CSS selector syntax, at-rules, media queries, keyframes, custom
properties, and nesting. Production mode minifies; `mode = "development"` writes readable output.
CSS Module class prefixes use the complete hex-encoded normalized module ID and local class name,
so equal local names from different module files remain distinct. Composition and named exports
are unsupported. CSS `@import` is kept as a separately hashed stylesheet dependency; static import
order follows depth-first JavaScript module evaluation, duplicate links are deduplicated, and HTML
places root stylesheet links before the app module. Static local `url()` references are copied to
hashed `assets/media/` files after project-root and symlink checks. Data and HTTP(S) URLs remain
unchanged; other schemes and invalid paths fail with CSS source locations.

The emitted layout includes `assets/styles/<sha256>.css` and `assets/media/<sha256>.<ext>`. Manifest
schema version 4 records ordered entrypoint stylesheet files, direct module-to-stylesheet edges,
CSS import edges, CSS Module mapping module IDs, media assets, and final-byte hashes. A lazy
module's transitive stylesheet closure is derived by following its static module dependencies and
each stylesheet's imports. A CSS Module dependency identifies its generated JavaScript mapping
module, while the module's direct stylesheet list identifies the CSS asset. CSS source maps remain
future work. Lazy module stylesheets are loaded
alongside their native dynamic import, and the import does not resolve until both are ready. Failed
stylesheet links and their cached failures are removed so a later navigation can retry. A
Tailwind-like utility system and CSS debugging and inspection tools are goals to explore, not
prerequisites for this compiler milestone.

The development experience should eventually explain where a style came from, which selector or
utility contributed it, and which compiled stylesheet contains it.

## 7. SPA routing

`@myrid/router` is a separate ESM package over native `history`, `location`, `URL`, and
`URLSearchParams`. It supports root, static, and `:parameter` paths with exact segment matching;
more literal segments take precedence and ambiguous equal-precedence overlaps fail during router
construction. `RouterView` stages a route component inside a new runtime owner, updates browser
history only after successful setup, swaps only the route subtree, and disposes the prior route
owner. The application shell and its shared state stay mounted.

Route errors go to the configured `onError` callback. Failed setup cleans staged ownership and
preserves the old view; a failed back/forward render restores the old URL. Unknown routes render
the configured not-found component or an accessible default message. Lazy route loaders keep the
current view visible until a candidate module loads and renders, and newer navigations supersede
older pending work. Multiple views share router-level navigation listeners and disposal of a view
does not commit its pending route. Nested layouts and route guards remain unsupported. See
[`ROUTING.md`](ROUTING.md) for the browser API and edge behavior.

## 8. Browser communication

Provide first-party, typed abstractions over native browser APIs:

- HTTP requests: `fetch`.
- Bidirectional realtime: `WebSocket`.
- Server-sent events: `EventSource`.
- Upload/download streaming: Fetch request/response streams and native readable streams.

The communication layer should eventually support typed request/response contracts, cancellation, timeouts, consistent errors, authentication hooks, upload/download progress where browser APIs permit it, retries only when safe, and explicit WebSocket reconnection policies.

Do not add Axios by default. Avoid building a custom HTTP protocol or reimplementing the browser networking stack.

## 9. Backend and FastAPI integration

The compiler and browser runtime must not depend on FastAPI. A lightweight static-hosting example
currently lives in `examples/deploy/fastapi_app.py`; it is not a separately installable integration
package. A future FastAPI integration may:

- Mount or serve the compiled static output.
- Provide an explicit SPA fallback for application-navigation routes.
- Leave API paths and WebSocket paths under the application's control.
- Optionally consume FastAPI's OpenAPI schema to generate typed frontend API declarations.
- Provide development-mode integration where appropriate.

A deployment should be equally possible behind a CDN, Nginx, object storage/static hosting, or
another backend. The FastAPI integration is a convenience and a typed integration surface, not a
requirement. `examples/deploy/nginx.conf` shows the corresponding static-host rules.

Suggested route partition for examples: `/assets/*` for static assets, `/api/*` for HTTP APIs, `/ws/*` for WebSockets, and other known application-navigation paths for the SPA shell. This is a convention for examples, not a hard-coded rule imposed on all deployments.

## 10. Developer tools

The CLI currently provides `init`, `check`, and `build`. `init` vendors the current runtime source
and declarations into a local package because the first-party npm packages remain private; it does
not add the router by default. The generated `frontend/index.html` is a reference shell because
build output currently uses a compiler-generated HTML document. `check` performs compiler analysis
without emitting or modifying `dist`, then runs TypeScript when configured.

The CLI also provides `dev` and `preview`. `dev` serves under the manifest's public base, watches
reachable source/CSS/media files, their package metadata, root package manager metadata, and
`myrid.toml`, then runs full compiler rebuilds and injects a polling full-page reload client. The
compiler has no reusable incremental graph API yet, so rebuild work is not incremental. `preview`
reads the configured output directory and the base recorded in its version 4 manifest; it refuses
missing/incompatible output and does not compile source. Both servers use one-year immutable cache
headers only for content-fingerprinted assets, no-store for HTML/manifest, and real 404 responses
for missing assets. SPA fallback is limited to extensionless HTML document requests outside asset
directories.

Planned tools include:

- Rust CLI development server, file watching, preview, and analysis.
- Repository file-size auditor (`scripts/check-file-sizes.mjs`, configured by
  `scripts/file-size-policy.json`) and engineering guides under `docs/engineering/`.
- File watcher and incremental rebuilds.
- Development diagnostics with source locations.
- Release-like preview mode with source maps and inspectable generated output.
- Optimization reports and original-to-generated source inspection.
- CSS/style inspector and source mapping.
- VS Code extension for commands, diagnostics, snippets, project configuration, previews, and eventually an LSP.
- Rust-based formatter/linter when framework-specific rules justify them.

Use TypeScript/TSX language support already provided by VS Code and TypeScript. Add Myrid-specific editor support rather than duplicating generic TypeScript language features.

## 11. Security and trust boundaries

- Obfuscation is optional and is not a security boundary. Browser-delivered code can be retrieved and inspected.
- Never ship secrets, private credentials, authorization decisions, or trusted business logic to the browser.
- Static files are public unless the hosting layer explicitly protects them; filenames and folder names do not confer access control.
- Validate data on the server even if the frontend uses generated types.
- Treat HTML injection, URL handling, authentication, WebSocket origins, CORS, and asset path resolution as explicit security concerns.
- Keep third-party dependencies small, audited, and accompanied by license notices.

## 12. Non-goals for the first vertical slice

Do not implement SSR, a custom bytecode VM, a JavaScript engine, a custom TypeScript type checker,
a custom network protocol, automatic obfuscation, a complete design system, user-configurable
adaptive heuristics, or a full language server as part of the current vertical slice. The current
adaptive heuristic is an internal delivery policy, not an application extension API.
