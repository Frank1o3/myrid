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
- Eager, progressive, and eventually adaptive module-delivery strategies.
- First-party browser communication helpers built on native Fetch, WebSocket, EventSource, and Streams APIs.
- Optional, separately installable integrations, beginning with FastAPI and OpenAPI type generation.
- Developer tools that explain compiler transformations and help inspect generated JavaScript and CSS.

Myrid is not React-compatible and does not intend to reproduce React's runtime architecture. It uses standard TSX syntax so developers can reuse existing TypeScript language tooling.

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
- [`AGENTS.md`](AGENTS.md) for repository-wide agent instructions.
- [`IMPLEMENTATION_PROMPT.md`](IMPLEMENTATION_PROMPT.md) for the initial coding-agent task.

## First compiler proof

Milestone 1 includes a deliberately small compiler proof. Build the example from the repository root:

```sh
cargo run -p myrid-cli -- build examples/hello
```

For a browser smoke check, build the example, serve the repository root with
`python3 -m http.server 8765`, and open `http://127.0.0.1:8765/tests/browser-smoke.html`. The page
checks the runtime primitives, then imports the generated counter and verifies that clicks update
one existing text node without replacing its parent or registering duplicate handlers. It also
checks listener cleanup, repeated disposal, DOM removal, and remounting.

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

The build writes:

```text
examples/hello/dist/
├── index.html
├── manifest.json
└── assets/
    ├── app.<sha256>.js
    ├── runtime.<sha256>.js
    └── modules/            # one hashed file for each local dependency
```

`index.html` loads the primary entry module. Local modules keep their ES module boundaries and are
emitted once, including modules shared by multiple entries. File names contain deterministic
transitive graph fingerprints; the manifest also records SHA-256 hashes of the final emitted bytes.
Builds leave unrelated files in the output directory, so remove old generated files from `dist`
when changing from the earlier fixed `app.js` / `runtime.js` layout.

The version 1 manifest has these fields:

| Field | Meaning |
| --- | --- |
| `schema_version` | Manifest schema version, currently `1`. |
| `entrypoints` | Entry name mapped to its source module ID and emitted file. |
| `modules` | Emitted source module IDs, files, SHA-256 values, dependencies, re-exports, and entry sharing. |
| `runtime` | The first-party runtime asset and SHA-256 value, when used. |
| `analysis` | Runtime-unreachable source files, repeated references to a dependency, and circular dependency groups. |

Module IDs are normalized project-relative source paths. Dependency lists use those IDs, with
`@myrid/runtime` identifying the separate runtime asset. Type-only imports are checked for valid
local paths but do not add runtime graph edges or generated modules.

The current TSX subset accepts named imports of `signal`, `effect`, `onCleanup`, and `createOwner` from
`@myrid/runtime`, one synchronous `App` function with no parameters, local initialized `const`
declarations, and one returned intrinsic JSX element. Nested intrinsic elements, JSX text,
JavaScript expression children, quoted string attributes, `className`, and `onClick` / `onInput`
bindings are supported. Each expression child is placed in a stable text node and evaluated by a
reactive effect; changing a dependency updates that node without rebuilding its parent or
reregistering event handlers. Static DOM creation and event registration happen once per mount.
Whitespace-only formatting nodes are omitted, standard character references in JSX
text and quoted attributes are decoded, and isolated surrogate references are rejected.

This is a subset of standard TSX syntax, not full TypeScript support. Nested/custom components,
fragments, spreads, destructured or typed local declarations, extra component statements,
non-string attributes, and TypeScript-only expression syntax in the entry component are rejected
with source-located diagnostics. Project-local `.ts` and `.tsx` utility modules can use TypeScript
syntax; Oxc strips types but does not type-check. Imported TSX modules cannot contain JSX yet, so
general component composition remains out of scope. Imports from other packages are rejected except
for `@myrid/runtime`. Type checking remains separate from the Rust compiler. The first-party runtime
uses strict JSDoc checking, and the example can be checked with the workspace scripts:

```sh
npm ci
npm run typecheck:runtime
npm run typecheck:example
```

The runtime package is `packages/myrid-runtime`. The compiler resolves the supported package
specifier to the separate first-party runtime asset; this is explicit single-package resolution,
not general package resolution. Relative imports accept `.ts`, `.tsx`, extensionless `.ts` then
`.tsx`, and `index.ts` then `index.tsx`. `.js` specifiers map to `.ts` then `.tsx`; `.jsx` maps to
`.tsx`. Imports that resolve outside the configured project root are rejected, including symlinks
that point outside it. Dynamic imports are rejected until a later chunk-planning milestone.

The primary entry module exports `mountApp(target)` and default-exports the handle for its automatic
`#app` mount. Calling `dispose()` releases owned effects, listeners, and cleanups and removes the
generated root. A second mount on the same target disposes the previous Myrid mount first. Other
named entries are ordinary modules and do not mount automatically.

Owner cleanup order is deterministic: event listeners are aborted first, child effects and owner
scopes are disposed in reverse creation order, then cleanup callbacks run in reverse registration
order. All callbacks run even when one throws. Runtime unit tests use Node's built-in test runner;
the browser smoke page also checks actual DOM removal and remount behavior:

```sh
npm run test:runtime
```

The Rust workspace uses edition 2024 and declares Rust 1.98 as its minimum version because the
selected Oxc 0.164 parser, transformer, and code generator require it. Oxc parses TypeScript and
standard TSX; Myrid validates the entry component subset and performs its own DOM lowering. Oxc
prints ordinary module JavaScript for non-entry files and expressions used by Myrid's TSX lowering;
the compiler does not produce React calls or a JSX runtime.

Workspace checks:

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## License

Myrid is intended to use the BSD 3-Clause License (`BSD-3-Clause`). See [`LICENSE`](LICENSE). Third-party dependencies and contributions retain their own applicable license terms.

## Name

**MYRID** stands for **Modular Yet Reactive Interface Development**. The name is also inspired by *myriad*: many independent pieces working together as one application.
