# Instructions for coding agents

These instructions apply to the entire Myrid repository unless a deeper `AGENTS.md` overrides them.

## Before changing anything

1. Read `README.md`, `docs/ARCHITECTURE.md`, `docs/DECISIONS.md`, and `docs/ROADMAP.md`.
2. Inspect the existing repository, `Cargo.toml`, workspace members, package manifests, and `git status` before editing.
3. Preserve the user's existing Git repository, branch, history, and uncommitted work. Never run `git init`, delete `.git`, reset branches, or discard user changes.
4. Treat documented decisions as constraints. If a decision needs to change, explain why and update the decision record rather than silently changing direction.
5. Prefer a small, working, tested vertical slice over broad scaffolding or large amounts of placeholder code.

## Product direction

Myrid means **Modular Yet Reactive Interface Development**. It is an experimental, compiler-first UI framework.

- Developer-facing language: modern TypeScript and standard TSX.
- TSX must follow the standard TypeScript JSX grammar. Do not invent a custom component file extension or a new markup grammar.
- Myrid owns the JSX semantics and transformation. Do not generate React elements, import React, depend on React, or claim React compatibility.
- Compiler implementation: Rust, organized as a Cargo workspace.
- Browser execution: ordinary JavaScript ES modules and native browser APIs. Keep the browser runtime small and first-party.
- Rendering direction: fine-grained reactivity and targeted DOM updates, not a mandatory virtual-DOM reconciliation loop.
- Delivery direction: static-first SPA output, native ES modules, route/feature chunks, content-hashed assets, and a manifest.
- Backend integration: backend-independent core with an optional first-party FastAPI integration.
- Browser communication should use native `fetch`, `WebSocket`, `EventSource`, and stream APIs behind Myrid's small first-party abstractions. Do not add Axios or another HTTP client by default.
- A Python/FastAPI integration is a separate package and must not become a dependency of the Rust compiler or browser runtime.

## Engineering boundaries

- Do not implement a JavaScript engine, browser engine, Node.js, Bun, a complete TypeScript type checker, or a custom bytecode VM.
- Do not write a complete TypeScript/TSX parser from scratch. Evaluate established Rust parser/tooling options (for example, Oxc) and verify their current APIs and limitations before adopting them.
- Keep parsing, semantic analysis, IR, optimization, chunk planning, JS generation, CSS processing, CLI, and runtime boundaries explicit.
- Use TypeScript's own tooling for type-checking where appropriate. Syntax transformation and type-checking are separate responsibilities.
- Generate ordinary JavaScript and CSS. An internal IR is welcome; a custom browser bytecode format is not an initial requirement.
- Preserve program semantics. Never apply an optimization merely because it makes output shorter. In particular, do not rewrite recursion or control flow without proving equivalence.
- Minification and identifier mangling are production optimizations. Obfuscation is optional and is not a security boundary. Never describe browser-delivered code as secret or secure because it is obfuscated.
- Never place secrets, authorization rules, or trusted business logic in browser code.
- Avoid premature adaptive-network heuristics. Start with correct static ES-module loading and caching; add adaptive delivery only with measurable criteria and fallbacks.
- Never make the browser runtime depend on Node.js APIs.

## Dependency and security policy

- Keep dependencies minimal and purposeful. Prefer platform-native browser capabilities where appropriate.
- Before adding a dependency, explain its purpose, maintenance state, license, bundle/runtime impact, and whether existing platform functionality is sufficient.
- Do not copy code from dependencies into Myrid without preserving its license and notices.
- Do not invent security guarantees. Validate network inputs, handle errors, avoid unsafe HTML injection, and test boundaries.
- Do not add secrets, real credentials, private keys, or local environment files to the repository.

## Rust quality requirements

- Use the workspace's configured Rust edition and minimum supported Rust version. Do not silently raise the MSRV.
- Keep crates focused and avoid circular crate dependencies.
- Public APIs should be documented. Prefer explicit error types and actionable diagnostics over panics.
- Add unit tests for parsing, IR transformations, code generation, module planning, and CLI behavior as those features are implemented.
- Run formatting, tests, and Clippy for the affected workspace before claiming completion. Report commands that could not be run and why.
- Do not add `unsafe` unless essential; isolate it, document invariants, and add tests.

## TypeScript and browser-runtime quality requirements

- Use strict TypeScript settings.
- Keep browser-facing code independent of Node APIs and Node-only packages.
- Prefer native DOM types and explicit public types.
- Test reactive updates, event lifecycle, cleanup, route transitions, module loading, and error handling in a real browser when those features exist.
- Never claim browser compatibility based only on successful Rust compilation.

## Repository and workflow requirements

- Keep internal Rust crates in the Cargo workspace and JavaScript/TypeScript packages in a package-manager workspace when one is introduced. Do not use Git submodules merely to organize directories in this repository.
- Keep the FastAPI integration separately installable and optional.
- Update documentation and examples when public syntax, configuration, CLI behavior, or output layout changes.
- Do not create a large number of empty crates or packages just to match a proposed directory tree. Add a module when there is a real boundary and implementation need.
- Do not fabricate benchmark results. Benchmarks must state hardware, runtime/browser, test method, and comparison conditions.
- Do not modify generated files manually when they can be regenerated from their source.

## Working with the user

- The user is developing on Linux and VS Code, and prefers modern TypeScript, Rust tooling, explicit behavior, and minimal unnecessary dependencies.
- Explain consequential architectural choices and trade-offs in plain language.
- Work incrementally. At the end of each milestone, summarize files changed, tests run, known limitations, and the next smallest useful milestone.
- If a requested change conflicts with these instructions or an architectural decision, identify the conflict and propose the smallest safe resolution.
