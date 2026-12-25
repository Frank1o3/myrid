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

For a browser smoke check, serve the repository root with `python3 -m http.server 8765` and open
`http://127.0.0.1:8765/tests/browser-smoke.html`. The page imports the generated module, checks the
rendered DOM, clicks the example button, and displays a pass or fail result.

The example project uses this `myrid.toml` configuration:

```toml
entry = "src/main.tsx"
output = "dist"
```

The build writes:

```text
examples/hello/dist/
├── index.html
└── assets/
    └── app.js
```

The initial TSX subset accepts one synchronous `App` function with no parameters and one returned
intrinsic JSX element. Nested intrinsic elements, JSX text, JavaScript expression children, quoted
string attributes, `className`, and `onClick` / `onInput` bindings are supported. Expression
children are evaluated once when the page loads, whitespace-only formatting nodes are omitted,
and standard character references in JSX text and quoted attributes are decoded. Isolated
surrogate references are rejected. The compiler emits direct DOM creation and event registration;
it does not implement reactive updates yet.

This is a subset of standard TSX syntax, not full TypeScript support. Nested/custom components,
fragments, spreads, props, imports, extra component statements, non-string attributes, and
TypeScript-only syntax inside expressions are rejected. Type checking remains separate; with
TypeScript installed, the example can be checked with:

```sh
tsc --noEmit --strict --jsx preserve examples/hello/src/myrid-jsx.d.ts examples/hello/src/main.tsx
```

The Rust workspace uses edition 2024 and declares Rust 1.98 as its minimum version because the
selected Oxc 0.164 parser and code generator require it. Oxc parses standard TSX; Myrid validates
the subset and performs its own DOM lowering. Oxc's code generator prints JavaScript expressions,
not React calls or JSX runtime calls.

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
