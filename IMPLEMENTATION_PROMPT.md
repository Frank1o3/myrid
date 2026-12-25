# Initial coding-agent prompt for Myrid

You are implementing **Myrid**, an experimental compiler-first UI framework. Read the repository's `AGENTS.md`, `README.md`, and all files in `docs/` before changing code. Treat those documents as the current project specification.

## Context and non-negotiable direction

Myrid stands for **Modular Yet Reactive Interface Development**.

- The compiler is written in Rust and lives in a Cargo workspace.
- Application authors use modern TypeScript and standard `.tsx` syntax.
- TSX follows the standard TypeScript JSX grammar, but Myrid defines its own component semantics and compiler lowering.
- Do not use React, generate React elements, depend on React, or promise React compatibility.
- The browser runtime is small, first-party JavaScript/TypeScript using native browser APIs.
- The rendering direction is fine-grained reactivity and targeted DOM updates.
- Production output is static HTML, CSS, JavaScript ES modules, and a manifest. Client-side navigation should not require document reloads.
- Backend support is optional. FastAPI is a separately installable first-class integration, not a dependency of the compiler or browser runtime.
- Browser networking abstractions should wrap native Fetch, WebSocket, EventSource, and Streams APIs. Do not add Axios by default.
- The intended license is BSD-3-Clause.

## Critical repository safety rules

The user has already initialized Git and created the project directory. Do not run `git init`, delete `.git`, change branches, reset history, or discard uncommitted changes. Do not run destructive cleanup commands. Inspect the current tree and `git status` first. The user has manually begun converting the root Cargo manifest into a virtual workspace; inspect and preserve that work rather than replacing it blindly.

Do not create a large pile of empty crates or packages. Do not attempt to implement the whole framework in one pass. Do not invent benchmark numbers, security guarantees, compiler features, or working APIs that have not been implemented and tested.

## First action: audit and report

1. Inspect the repository tree, root `Cargo.toml`, existing workspace members, Git status, and current configuration files.
2. Identify whether the root manifest is a valid Cargo virtual workspace and whether it has at least one valid member.
3. Read the current stable Rust toolchain and workspace edition/MSRV choices. Do not silently raise the minimum supported Rust version.
4. Check which requested starter files already exist. Preserve user edits; merge rather than overwrite.
5. Identify the smallest missing pieces needed for the first compiler vertical slice.
6. Return a concise audit and a proposed file-level plan before making broad changes. You may proceed with safe, local fixes that are clearly required by the existing specification.

## Initial implementation scope: Milestone 1 only

Implement a small, end-to-end compiler proof. Do not attempt the router, full component library, FastAPI integration, adaptive networking, VS Code language server, complete CSS system, formatter, or obfuscator yet.

### A. Workspace and crate boundaries

Create only the crates needed for this milestone, likely:

- `crates/myrid-cli`: command-line entry point and `myrid build` command.
- `crates/myrid-compiler`: project compilation orchestration and public compiler API.
- `crates/myrid-ir`: only if a distinct IR crate is justified by actual compiler boundaries; otherwise start with a module inside the compiler crate.

Use the existing workspace conventions. Centralize shared package metadata such as edition and `BSD-3-Clause` license in `[workspace.package]` if the root manifest supports it. Use `license.workspace = true` in member crates. Keep dependency versions compatible and explain new dependencies.

### B. Parser and TypeScript strategy

Do not write a complete TypeScript or TSX parser. Evaluate a maintained Rust parser/tooling option, including Oxc, and verify its current TSX parser and code-generation capabilities before choosing. Record the choice and trade-offs.

Keep type-checking separate from parsing/transformation. Do not implement TypeScript's full type system. Define a path for invoking an installed TypeScript checker as a separate validation step, but do not make a runtime dependency on Node.js.

### C. Minimal supported input

Define and document a deliberately small initial TSX subset. Prefer a simple function component with intrinsic HTML elements, text children, expression children, and basic event binding. Do not claim full TypeScript/JSX support until it is implemented and tested.

Use a tiny example application that can demonstrate the compiler's output. Keep the example's syntax standard TSX. The compiler must apply Myrid-owned semantics; it must not lower to React calls.

### D. Minimal output

Implement `myrid build` so it reads a minimal documented project configuration and entry point and writes a `dist/` directory containing:

- `index.html` referencing generated assets;
- at least one ordinary JavaScript ES module;
- any minimal runtime code genuinely needed by the example.

Use predictable output initially. Content hashing, chunk splitting, route-level lazy loading, and a full manifest can be added in later milestones. Do not simulate these features with empty files.

### E. Diagnostics and tests

- Errors must identify the source file and, when available, line/column.
- Add unit tests for project discovery, parsing/lowering, and output generation.
- Add golden tests for representative generated JavaScript.
- Add a tiny browser smoke test if browser tooling is already available; do not add a large browser automation stack without explaining the cost.
- Confirm generated JavaScript uses browser APIs only and does not reference Node.js or React.
- Run `cargo fmt --all -- --check`, `cargo test --workspace`, and `cargo clippy --workspace --all-targets -- -D warnings` when the workspace is ready. Report any command that cannot be run.

## Quality and implementation rules

- Keep modules and public APIs small, explicit, and documented.
- Prefer typed errors over `unwrap()`/`expect()` in production paths. A test may use them when appropriate.
- No `unsafe` unless essential and justified.
- Avoid speculative abstraction layers and generic plugin systems before there are two real use cases.
- Do not optimize by changing program semantics. Do not try to remove all recursion or rewrite arbitrary control flow.
- Do not implement obfuscation in this milestone. It is optional and not a security control.
- Do not create fake HTTP/SPA/FastAPI support in the first compiler proof.
- Do not modify `AGENTS.md`, architecture decisions, or the roadmap just to match an implementation shortcut. If the plan needs a change, explain it and update the relevant decision record.
- Keep any new dependencies minimal and document their license and purpose.

## Completion report

When Milestone 1 is complete, provide:

1. A summary of the actual implementation.
2. The exact files and crates added or changed.
3. The supported TSX subset and known limitations.
4. Commands run and their results.
5. A sample build command and the exact output tree.
6. Security and dependency notes.
7. The smallest next milestone, without starting it automatically.

Do not claim the framework is production-ready. The goal is a small, trustworthy, end-to-end proof that the Rust compiler can compile a Myrid TSX example into a working browser page without React.
