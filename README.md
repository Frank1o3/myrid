# Myrid

**Myrid — Modular Yet Reactive Interface Development**

Myrid is an experimental, compiler-first framework for building sophisticated browser interfaces with modern TypeScript and standard TSX. Its compiler is written in Rust. The intended output is a static, modular single-page application built from ordinary HTML, CSS, and JavaScript ES modules.

> **Project status: early design / pre-alpha.** The architecture and APIs are being established. Do not use Myrid for production applications yet.

## Vision

Myrid aims to combine an expressive component-development experience with a compiler-oriented execution model:

- Standard TypeScript and TSX syntax, with Myrid-owned component semantics.
- A Rust compiler with a documented intermediate representation and independent optimization passes.
- Fine-grained reactivity and targeted DOM updates through a small first-party browser runtime.
- Static-first SPA output with route and feature chunks, content-hashed assets, and a build manifest.
- Eager, progressive, and adaptive module-delivery strategies, with adaptive delivery as the default.
- First-party browser communication helpers built on native Fetch, WebSocket, EventSource, and Streams APIs.
- Optional, separately installable integrations, beginning with FastAPI and OpenAPI type generation.
- Developer tools that explain compiler transformations and help inspect generated JavaScript and CSS.

Myrid is not React-compatible and does not intend to reproduce React's runtime architecture. It uses standard TSX syntax so developers can reuse existing TypeScript language tooling.

## AI-assisted development

Myrid is developed with substantial AI assistance. AI tools and agents are used throughout the development process, including implementation, debugging, research, and documentation.

The project maintainer establishes the project's goals, architectural direction, and development priorities, and is responsible for reviewing and accepting changes.

AI-generated contributions are not assumed to be correct. Implementation quality is evaluated against the project's architectural requirements, documented behavior, and available tests.

## Proposed repository layout

```text
.
├── crates/                 # Rust workspace crates
├── packages/               # Browser/runtime TypeScript packages (when introduced)
├── integrations/
│   └── fastapi/             # Optional Python integration (when introduced)
├── examples/               # Small runnable examples
├── tests/                  # Compiler, runtime, integration, and browser tests
├── docs/                   # Architecture, decisions, and roadmap
├── .vscode/                # Shared VS Code workspace settings
├── AGENTS.md               # Instructions for coding agents
├── Cargo.toml              # Virtual Cargo workspace manifest
└── README.md
```

Only create a directory or crate when there is a real implementation boundary. This layout is a target, not a requirement to create empty placeholders.

## Architectural principles

1. **One codebase, many delivery units.** Developers work in one application; the compiler decides which modules are shared, eagerly loaded, or deferred.
2. **Static-first deployment.** A production build should be deployable to a static host or CDN. A backend is not required to render the frontend shell.
3. **Backend independence.** FastAPI is a first-class integration target, not a hard dependency or a requirement for hosting.
4. **Native browser primitives first.** The runtime should wrap browser APIs rather than recreate browser networking or module loading.
5. **Optimization must preserve semantics.** Smaller output is not worth changing application behavior.
6. **Inspectable builds.** Developers should be able to inspect generated output and receive understandable optimization reports.
7. **Small runtime, capable tooling.** Keep browser-side code lean; put parsing, analysis, planning, and compilation work in the Rust toolchain.

## Development status

See:

- [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) for the proposed system boundaries.
- [`docs/DECISIONS.md`](docs/DECISIONS.md) for settled and provisional decisions.
- [`docs/ROADMAP.md`](docs/ROADMAP.md) for implementation milestones.
- [`docs/engineering/FILE_SIZE_POLICY.md`](docs/engineering/FILE_SIZE_POLICY.md) for physical line-limit governance.
- [`docs/engineering/CODE_ORGANIZATION.md`](docs/engineering/CODE_ORGANIZATION.md) for crate, package, type, and test layout conventions.
- [`AGENTS.md`](AGENTS.md) for repository-wide agent instructions and navigation rules.
- [`IMPLEMENTATION_PROMPT.md`](IMPLEMENTATION_PROMPT.md) for the initial coding-agent task.

## First compiler proof

Milestone 1 includes a deliberately small compiler proof. Build the example from the repository root:

```sh
cargo run -p myrid-cli -- build examples/hello
```

For a browser smoke check, build the example, serve the repository root with
`python3 -m http.server 8765`, and open `http://127.0.0.1:8765/tests/browser-smoke.html`. The page
checks runtime primitives, generated global and module styles, route matching and navigation,
route-owner cleanup, back/forward, eligible and ineligible links, component composition, reactive
updates, repeated disposal, DOM removal, and remounting.

The example project uses this `myrid.toml` configuration:

```toml
entry = "src/main.tsx"
output = "dist"
```

Additional named module entry points can be listed in `[entries]`. The primary `entry` stays the
HTML application entry:

```toml
entry = "src/main.tsx"
output = "dist"

[entries]
admin = "src/admin.ts"
```

## CLI project setup and checks

Install the CLI from a Myrid checkout, create a project, then install its development dependencies:

```sh
cargo install --path <myrid-checkout>/crates/myrid-cli
myrid init my-app
cd my-app
npm install
myrid check
myrid build
```

`myrid init` also works without a name to scaffold the current directory. It refuses existing
scaffold-file collisions, creates the current `myrid.toml` format, and vendors the first-party
runtime source/types under `vendor/myrid-runtime` as a local file dependency. The router remains
optional. TypeScript is added as a development dependency; install creates the lockfile. The
generated `frontend/index.html` is a reference shell; the compiler currently generates
`dist/index.html` itself.

`myrid check` validates the compiler module/CSS graph without writing or changing build output. If
`tsconfig.json` exists, it also runs the project-local TypeScript checker (or `tsc` on `PATH`) with
`--noEmit`; if no config exists, it clearly reports that type checking was skipped. A configured
but unavailable TypeScript checker is an error with install guidance.

For a development server and a server for an existing production build:

```sh
myrid dev [PROJECT_DIR] [--host HOST] [--port PORT]
myrid preview [PROJECT_DIR] [--host HOST] [--port PORT]
```

`dev` builds first, serves the configured public base (default `127.0.0.1:3000`), watches reachable
source modules, CSS, media, package metadata, lockfiles, and project config, then performs a full
rebuild and browser page reload after changes. The compiler does not yet expose reusable
incremental graph state. `preview` uses the configured output directory and base recorded in its
version 4 manifest, defaults to port `4173`, and fails if an existing build is missing; it never
builds. Both servers serve hashed assets as immutable for one year, keep HTML and the manifest
uncached, and return real 404s for missing assets. An extensionless HTML navigation under the
configured base receives the SPA shell; asset paths do not.

The build writes:

```text
examples/hello/dist/
├── index.html
├── manifest.json
└── assets/
    ├── app.<sha256>.js
    ├── runtime.<sha256>.js
    ├── router.<sha256>.js   # emitted when @myrid/router is imported
    ├── styles/             # one content-hashed CSS file per imported stylesheet
    ├── media/              # content-hashed files referenced by CSS url()
    └── modules/            # one hashed JS file for each local dependency
```

`index.html` loads the primary entry module. Local modules keep their ES module boundaries and are
emitted once, including modules shared by multiple entries. File names contain deterministic
transitive graph fingerprints; the manifest also records SHA-256 hashes of the final emitted bytes.
Builds leave unrelated files in the output directory, so remove old generated files from `dist`
when changing from the earlier fixed `app.js` / `runtime.js` layout.

The version 4 manifest has these fields:

| Field | Meaning |
| --- | --- |
| `schema_version` | Manifest schema version, currently `4`. |
| `entrypoints` | Entry name mapped to its source module ID, emitted file, and ordered static root stylesheet files. |
| `modules` | Emitted project TypeScript, supported package ESM, and CSS mapping module IDs, files, SHA-256 values, static and dynamic dependencies, direct stylesheet source IDs, re-exports, and entry sharing. |
| `stylesheets` | Source stylesheet IDs, hashed CSS files, hashes, CSS `@import` relationships, copied media assets, CSS Module mapping IDs, and configured entrypoints that load them statically. |
| `runtime` | The first-party runtime asset and SHA-256 value, when used. |
| `analysis` | Runtime-unreachable source files, repeated references to a dependency, and circular dependency groups. |

## Styling and CSS Modules

Import global stylesheets for their side effects and CSS Modules with a default import:

```tsx
import "./styles/global.css";
import cardStyles from "./Card.module.css";

export function Card() {
  return <section className={cardStyles.card}>A locally styled card</section>;
}
```

Myrid parses and compiles CSS with Lightning CSS. Standard selectors and at-rules, media queries,
keyframes, custom properties, and CSS nesting are handled by the CSS parser and serializer. In
production (the default), output is minified; set `mode = "development"` in `myrid.toml` for
readable CSS. CSS Modules scope local classes with a deterministic prefix made from the full
hex-encoded normalized source path plus the local class name. Each module exports a frozen,
read-only-at-type-level mapping from original class keys to generated strings. The example's
`css-modules.d.ts` gives `*.module.css` imports `Readonly<Record<string, string>>` typing; it does
not claim exact per-file class-key checking.

Stylesheet order follows static imports in depth-first module evaluation order. Duplicate links
are removed. The HTML shell links entrypoint stylesheets before its application module. CSS
`@import` stays as a stylesheet dependency and points to a separate hashed CSS file, preserving its
media/layer conditions. CSS Module `composes`, CSS Module named exports, and CSS imports from
JavaScript with bindings are not supported. Global CSS must use a side-effect import. Lazy module
styles are excluded from initial HTML and loaded before the route component renders.

Relative CSS `url()` paths resolve from their stylesheet and must stay inside the configured
project root, including through symlinks. Referenced files are copied to `assets/media/` under a
SHA-256 name, and CSS URLs are rewritten. Data URLs and HTTP(S) URLs are kept. Other protocols,
missing files, and path escapes produce source-located errors. Myrid does not optimize or convert
image formats.

Manifest version 4 adds ordered direct stylesheet source IDs to each module, including global CSS
imports. A lazy module's stylesheet closure is derived by walking its static `dependencies`, adding
each module's direct `stylesheets`, then following stylesheet `imports`. For CSS Modules,
`dependencies` records the generated JavaScript mapping module while `stylesheets` records the
corresponding CSS asset. The manifest does not
duplicate that transitive closure. Version 3 consumers must account for the new module field before
accepting version 4. Static `dependencies` remain separate from `dynamic_dependencies`; the manifest
also records the normalized public `base` and selected `delivery` mode. Dynamic imports must use
literal relative paths, and the compiler preserves native `import()` and browser module caching.

Set the global delivery strategy and public asset path in `[build]`:

```toml
[build]
delivery = "adaptive" # adaptive (default), eager, or progressive
base = "/"            # use "/my-app/" when hosted below that path
```

Lazy routes use `load: () => import(...).then(module => module.Component)`. The router keeps the
current route visible until the new component has loaded and rendered successfully.

Manifest schemas 2 and 3 added stylesheet/media records and dynamic-delivery relationships in
earlier milestones. Schema version 4 adds direct module-to-stylesheet relationships; consumers
must check `schema_version` before reading version-specific fields. See
[`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) for the current contract.

Module IDs are normalized project-relative paths, including reachable installed package files under
`node_modules`. Dependency lists use those IDs, with `@myrid/runtime` and `@myrid/router`
identifying separate first-party assets. Type-only imports are checked against local files or
supported package declaration targets but do not add runtime graph edges or generated modules.

The current TSX compiler lowers JSX across all reachable `.tsx` modules (both the primary `app`
entry and reusable component modules). It supports ordinary TypeScript/TSX function components
(named exports, default exports in reusable modules, arrow components, typed props interfaces/type
aliases, destructured props, and member-expression component references), intrinsic HTML elements,
component invocation, static/dynamic properties, shorthand boolean attributes, `class` and
`className`, events (`onClick`, `onInput`, `onChange`, `onSubmit`, `onFocus`, `onBlur`, `onKeyDown`,
`onKeyUp`), XML entity decoding (rejecting isolated surrogates), and a single lazy default
`children` slot.

Components return a single DOM `Node` and execute inside an independent `createOwner` scope via
`renderComponent` (or `mount` for root mounting). Signals passed as props are **not**
auto-unwrapped: pass the signal object directly (`count={count}`) so the receiver explicitly
subscribes via `props.count.get()`. JSX children passed to a component are compiled into an opaque
lazy `ChildContent` callback (`createChildren((parent) => ...)`) that executes only when inserted
by the receiving component, inside that slot's owner scope. Dynamic expression children and dynamic
element attributes update a single persistent text marker or DOM property/attribute via `effect`
without rebuilding the element or re-registering event listeners.

Fragments (`<>...</>`), spread attributes/children, namespaced tags/attributes, duplicate
props/attributes, passing both a `children` attribute and JSX children, literal non-function event
handlers, unsupported `on*` events, and `export default` in the primary `app` entry (reserved for the
mounted handle) are rejected with source-located diagnostics. Reusable component modules never
auto-mount when imported. Literal relative and supported package dynamic imports are supported;
variable-based module paths and unsupported package formats remain rejected. Type checking remains
separate from the Rust compiler. The first-party runtime and router use strict JSDoc checking, and
the example (including its reusable components) can be checked with the workspace scripts:

```sh
npm ci
npm run typecheck:runtime
npm run typecheck:router
npm run typecheck:example
```

The runtime and router packages are `packages/myrid-runtime` and `packages/myrid-router`. The
compiler resolves their specifiers to separate first-party assets. In addition, the initial npm
resolution slice reads the existing `node_modules` tree and includes only reachable package
modules; it never contacts a registry or copies the whole tree. The application package manager
still owns installation and lockfiles.

The currently tested package contract is intentionally narrow:

- Bare imports and exact package subpaths resolve through ancestor `node_modules` directories.
- `package.json` `exports` supports exact keys and the `browser`, `import`, `default`, and
  type-only `types` conditions. Export condition order follows the package manifest. Patterns and
  arrays are rejected. Without `exports`, root selection is `browser` string, then `module`, then
  `main`, then `index.mjs`; direct package subpaths are allowed only when `exports` is absent.
- Targets may be `.mjs`, `.js`, or extensionless (which probes `.mjs` then `.js`). Root `.js`
  entries selected through `main` or a plain `default` target require `"type": "module"`; package
  `"type": "commonjs"`, detected `require`/`module.require`/`exports` patterns, Node built-ins,
  JSON, Wasm, and other module formats receive diagnostics. A legacy root `.js` entry without ESM
  metadata is rejected with a likely-CommonJS diagnostic. `browser` must be an entry string;
  browser maps, package self-references, and export patterns are not supported yet.
- Nested dependencies and workspace symlinks whose canonical targets stay inside the project root
  are supported and deduplicated by canonical file identity. Symlinks outside the project are
  rejected. A real `nanoid@5.1.5` install/build smoke test passes with npm 12.2.3, Yarn Classic
  1.22.22, and pnpm 12.31.0 on Node 26.15.0; the pnpm build resolves its `.pnpm` virtual-store
  modules and emits no raw `node_modules` directory. This is one browser-ESM package across three
  installer layouts, not a broad package-manager compatibility guarantee.
- Type declaration targets are checked for existence and never emitted. This is not TypeScript type
  checking. Package-relative CSS imports and CSS media URLs use the existing CSS pipeline.

The deterministic resolver fixtures still construct package trees directly and do not use a
registry. The compiler reads installed files and package metadata, not npm/yarn/pnpm lockfiles. A
real `left-pad@1.3.0` npm install was also checked and fails at its legacy `.js` entry with an
actionable likely-CommonJS diagnostic. CommonJS remains unsupported; syntax detection is targeted
coverage, not a complete CommonJS parser or compatibility guarantee.

### Myrid project showcase

[`examples/runtime-showcase`](examples/runtime-showcase) is the repository's multi-page website, built with Myrid TSX, CSS, and **only** `@myrid/runtime`. It includes home, architecture, packages, and getting-started pages with shared components, a live signal playground, responsive styling, and CSS-driven motion.

The project is configured for GitHub Pages under `/myrid/`. [`.github/workflows/pages.yml`](.github/workflows/pages.yml) type-checks and builds pull requests; pushes to `main` publish the static `dist/` output. Enable **Settings → Pages → Build and deployment → Source → GitHub Actions** once in repository settings.

Run its checks and build from the repository root:

```sh
npx tsc --project examples/runtime-showcase/tsconfig.json
cargo run -p myrid-cli -- build examples/runtime-showcase
```
### Installed-package application example

[`examples/npm-app`](examples/npm-app) is a small routed application with `package.json`, a
committed npm lockfile, a strict TypeScript configuration, local first-party runtime/router
dependencies, and the external `nanoid` package. Run its install, type check, and build from the
repository root:

```sh
npm ci --prefix examples/npm-app --workspaces=false
npm --prefix examples/npm-app run typecheck
npm --prefix examples/npm-app run build
npm run test:browser:npm-app
```

The example uses `nanoid` at runtime and TypeScript only for development checks. Its lazy feature
route stays a dynamic graph edge, and the build emits only reachable application/package modules;
the generated `dist/` contains no copied `node_modules`. The current compiler generates
`dist/index.html`; `frontend/index.html` is a source shell and is not consumed by the build yet. The
Firefox example command reuses the installed dependency tree and never runs a package install.

Relative project imports accept `.ts`, `.tsx`, `.mjs`, and `.js` files. Extensionless resolution
probes `.ts`, `.tsx`, `.mjs`, `.js`, then matching `index` files; trailing-slash specifiers probe
only index files. Explicit `.js` specifiers try `.ts`, `.tsx`, then the JavaScript file, while
`.mjs` resolves exactly and `.jsx` maps to `.tsx`. Imports that resolve outside the configured
project root are rejected, including symlinks that point outside it. Literal dynamic imports,
including package imports, are emitted as independently hashed native modules.

The primary entry module exports `mountApp(target)` (delegating to `mount(App, target)`) and
default-exports the handle for its automatic `#app` mount. Any component can be mounted and
unmounted independently with `mount(Component, target, props)`. Calling `dispose()` releases owned
listeners, child component owners/effects, and cleanups and removes the generated root. A second
mount on the same target disposes the previous Myrid mount first. Other named entries and imported
component modules do not mount automatically.

Runtime exports from `@myrid/runtime` are `signal`, `effect`, `onCleanup`, `createOwner`,
`createChildren`, `mount`, `renderComponent`, `listen`, `setProp`, and `insert`. Owner cleanup
order is deterministic: event listeners are aborted first, child effects and owner scopes are
disposed in reverse creation order, then cleanup callbacks run in reverse registration order. All
callbacks run even when one throws. Runtime unit tests use Node's built-in test runner; the browser
smoke page also checks actual DOM composition, independent lifecycle, lazy children, signal props,
mount/unmount/remount, and error cleanup:

```sh
npm run test:runtime
npm run test:router
```

## SPA routing and deployment

Import `createRouter`, `RouterView`, and `Link` from `@myrid/router`. The router supports static
and `:parameter` paths, static-route precedence, a configurable base path, query/hash access,
not-found components, native history navigation, and route-local owner disposal while preserving
the application shell. Route definitions and lifecycle behavior are documented in
[`docs/ROUTING.md`](docs/ROUTING.md).

Static hosts must return `index.html` for eligible application document requests while returning
real 404 responses for missing assets. The Nginx configuration and FastAPI static-host example
live in `examples/deploy/`; see [`docs/DEPLOYMENT.md`](docs/DEPLOYMENT.md) for cache rules and
commands. The FastAPI example is a small deployment reference, not a separately packaged
integration.

The Rust workspace uses edition 2024 and declares Rust 1.100.1 as its minimum version. Oxc 0.164
parses TypeScript and standard TSX and strips TypeScript type syntax; Myrid lowers JSX across all
reachable `.tsx` modules directly to `@myrid/runtime` DOM and component-invocation calls. The
compiler does not produce React calls or a JSX runtime.

Workspace checks:

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
npm run check:file-sizes
npm run test:file-sizes
```

## License

Myrid is intended to use the BSD 3-Clause License (`BSD-3-Clause`). See [`LICENSE`](LICENSE). Third-party dependencies and contributions retain their own applicable license terms.

## Name

**MYRID** stands for **Modular Yet Reactive Interface Development**. The name is also inspired by *myriad*: many independent pieces working together as one application.
