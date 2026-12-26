# Instructions for coding agents

These instructions apply to the entire Myrid repository unless a deeper `AGENTS.md` overrides them.

## Repository navigation protocol

To minimize unnecessary context reading and keep edits focused:

1. Read only the relevant architectural instructions (`docs/ARCHITECTURE.md`, `docs/DECISIONS.md`,
   `docs/ROADMAP.md`, and `docs/engineering/*` as needed for the task).
2. Identify the task's affected subsystem before opening source files.
3. Search for relevant symbols and definitions before opening large files.
4. Inspect only relevant implementation files (or line ranges) and their immediate dependencies.
5. Follow call sites when modifying public interfaces.
6. Read relevant tests before changing behavior.
7. Avoid repeatedly reading unrelated documentation or source files.
8. Prefer targeted file inspection over opening the entire repository.
9. Split files only when they exceed established limits and responsibilities separate cleanly. See
   `docs/engineering/FILE_SIZE_POLICY.md` and `docs/engineering/CODE_ORGANIZATION.md`.
10. Update documentation only where the implementation changes documented behavior.

## Before changing anything

1. Inspect `Cargo.toml`, affected package manifests, and `git status` before editing.
2. Preserve the user's existing Git repository, branch, history, and uncommitted work. Never run
   `git init`, delete `.git`, reset branches, or discard user changes.
3. Treat documented decisions as constraints. If a decision needs to change, explain why and update
   `docs/DECISIONS.md` rather than silently changing direction.
4. Prefer a small, working, tested vertical slice over broad scaffolding or placeholder code.

## Product direction

Myrid (**Modular Yet Reactive Interface Development**) is an experimental, compiler-first UI
framework:

- Standard TypeScript and TSX (`.ts`, `.tsx`). No custom component extension or markup grammar.
- Myrid owns JSX semantics and lowering; never generate React elements, import/depend on React, or
  claim React compatibility.
- Rust compiler in a Cargo workspace; small first-party ES-module browser runtime with native APIs
  and fine-grained reactivity (no mandatory virtual DOM).
- First-party browser runtime and router packages, resolved explicitly by the compiler without
  general npm package resolution.
- Static-first SPA output with native ES modules, content-hashed assets, and a versioned manifest.
- Backend-independent core with an optional, separately installable FastAPI integration.

## Engineering boundaries

- Do not implement a JS/browser engine, Node.js/Bun, complete TS type checker, or bytecode VM.
- Reuse maintained Rust tooling (currently Oxc 0.164) for TS/TSX parsing and type removal; use
  TypeScript tooling separately for type checking.
- Keep parsing, analysis, lowering, graph/planning, output, CLI, and runtime boundaries explicit.
- Keep CSS parsing, CSS Module mapping, stylesheet dependency resolution, and media asset emission
  within the compiler's `src/css/` subsystem; global CSS imports must not remain in emitted JS.
- Preserve semantics; never ship secrets, authorization rules, or trusted business logic to the
  browser. Obfuscation is optional and never a security boundary.
- Never make the browser runtime depend on Node.js APIs.

## Dependencies and security

- Keep dependencies minimal and purposeful. Justify any new dependency (purpose, maintenance,
  license, bundle/runtime impact, platform alternative) before adding it.
- Preserve third-party licenses/notices; validate inputs and avoid unsafe HTML injection.
- Never commit secrets, credentials, private keys, or local environment files.

## Quality and verification

- Rust: respect the workspace edition and MSRV; avoid circular deps and unnecessary `unsafe`; add
  unit tests and actionable source-located diagnostics.
- TypeScript/runtime: strict mode, no Node APIs, native DOM types, real-browser checks when DOM
  behavior changes.
- File size: run `npm run check:file-sizes` before finishing; do not add unapproved hard-limit
  exceptions.
- Run formatting, tests, Clippy, runtime/example type checks, and runtime tests for affected areas;
  report any command that could not run and why.

## Working with the user

- The user works on Linux / VS Code and prefers modern TypeScript, Rust tooling, explicit behavior,
  and minimal dependencies.
- Keep repository changes incremental. Summarize files changed, tests run, known limitations, and
  the next smallest useful milestone.
- If a request conflicts with these instructions or a recorded decision, flag the conflict and
  propose the smallest safe resolution.
