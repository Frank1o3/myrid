# Code Organization Guide

This guide documents how Myrid organizes its current crates, packages, tests, scripts, and docs so
both contributors and AI coding agents can locate and change code cleanly without adding unnecessary
layers.

## Current repository layout

```text
crates/
  myrid-analysis/       # Owned module parsing, semantic analysis, symbols, references, diagnostics
  myrid-cli/            # Command-line entrypoint (`myrid build`)
  myrid-compiler/       # Config discovery, graph, resolution, TS/TSX lowering, output, manifest
packages/
  myrid-runtime/        # Browser-native reactive, ownership, and DOM runtime (`@myrid/runtime`)
    src/index.js        # Implementation (strict JSDoc checked via TypeScript)
    types/index.d.ts    # Public TypeScript declarations
    test/               # Node unit tests for runtime behavior
  myrid-router/         # Native History API router (`@myrid/router`)
    src/index.js        # Matching, navigation, links, and owner-backed route outlets
    types/index.d.ts    # Public TypeScript declarations
    test/               # Node route matching tests
examples/
  hello/                # Reference app demonstrating multi-module components and build output
  deploy/               # Nginx and FastAPI hosting examples with response tests
scripts/
  check-file-sizes.mjs  # Repository-wide line-count auditor (zero extra deps)
  file-size-policy.json # Centralized size policy, precedence, exclusions, and exceptions
  check-file-sizes.test.mjs
tests/
  browser-smoke.html    # Real-browser smoke suite for runtime and compiled example output
docs/
  ARCHITECTURE.md       # System boundaries and implemented pipeline
  DECISIONS.md          # Architectural decision records (D-001+)
  ROADMAP.md            # Ordered milestone plan
  engineering/          # Maintainability policies and contributor conventions
```

## Rust crates

- Keep crates aligned with real execution boundaries (`myrid-analysis`, `myrid-cli`, and
  `myrid-compiler`). Do not add empty placeholder crates for future milestones.
- `myrid-analysis` owns reusable single-module analysis: it parses TS/TSX/JS/JSX source with Oxc,
  exposes owned symbols, declarations, imports, exports, references, unused-local reports, and
  diagnostics, and never leaks borrowed AST or parser data through its public API. The compiler
  re-exports this analysis surface as `myrid_compiler::analysis`.
- Inside `crates/myrid-compiler/src/`:
  - `lib.rs`: minimal public re-export surface (`MyridError`, `SourceLocation`, `BuildReport`,
    `build_project`).
  - `config.rs`: `myrid.toml` discovery, entry validation, and output-path confinement.
  - `error.rs`: explicit error types and `source_location` helper.
  - `graph.rs`: module graph, import/re-export collection, path resolution, and root confinement.
  - `module.rs`: TypeScript-only Oxc transform and AST-based import specifier rewriting.
  - `tsx.rs`: Myrid-owned JSX lowering across `.tsx` modules followed by Oxc type removal.
  - `output.rs`: SCC-aware transitive hashing, asset naming, file emission, HTML shell, and manifest.
  - `css/`: Lightning CSS parsing/minification, CSS Module JS mappings, secure URL resolution,
    stylesheet dependency compilation, and hashed CSS/media outputs.
- Introduce a submodule (for example `src/output/manifest.rs` or `src/output/hash.rs`) only when a
  file approaches the 1,500-line warning threshold **and** holds clearly separable responsibilities
  with a clean interface.
- Avoid circular imports between modules; keep shared low-level helpers (like `source_location` or
  `rewrite_import_specifiers`) in the lowest module that owns that boundary.

## TypeScript and JavaScript packages

- Browser-facing packages live under `packages/` and must stay free of Node.js APIs.
- The compiler resolves `@myrid/runtime` and `@myrid/router` as explicit first-party package
  boundaries; this does not enable general npm package resolution.
- Keep implementation in `src/` and public type declarations in `types/` (`types/*.d.ts`).
- Do not let a single `index.js` grow into a catch-all as future subsystems arrive (such as styling
  or routing). Split into cohesive files (for example `reactivity.js`, `ownership.js`, `dom.js`)
  with a thin `index.js` re-export surface once the package approaches the warning threshold or
  gains a second distinct subsystem.
- Keep build-time developer tooling under `scripts/` so it never becomes a compiler or browser
  runtime dependency.

## Type definitions

- Public package contracts live in `packages/<name>/types/*.d.ts` (400 warning / 500 hard limit).
- Project-local JSX ambient declarations live alongside the example/app source
  (`examples/hello/src/myrid-jsx.d.ts`).
- CSS import ambient declarations live in a script-style `.d.ts` file so wildcard module patterns
  apply to source imports under TypeScript's bundler resolution.
- Split `.d.ts` files by subsystem once they approach 400 lines instead of centralizing unrelated
  compiler, router, styling, and networking types in one file.

## Tests

- Keep focused unit tests inline (`#[cfg(test)] mod tests`) next to small Rust modules while files
  stay well under the warning limit.
- Move large test suites into integration tests under `crates/<crate>/tests/` when inline tests
  push a production file toward 1,500 lines.
- Store golden output fixtures under `crates/myrid-compiler/tests/golden/` and keep them aligned
  with the real compiler output.
- Runtime unit tests live in `packages/myrid-runtime/test/*.test.mjs`.
- Tooling tests sit next to the script (`scripts/check-file-sizes.test.mjs`).
- Browser-only DOM/lifecycle checks live in `tests/browser-smoke.html`.

## Public APIs and boundaries

- Keep crate `lib.rs` and package `index.js` re-export surfaces small and intentional.
- Document public Rust items and public runtime functions/types with explicit signatures and error
  conditions.
- When changing a public signature, update all call sites, matching `.d.ts` declarations, and
  affected tests in the same change.
