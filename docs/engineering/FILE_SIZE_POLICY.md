# File Size Policy

Myrid enforces repository-wide physical line limits to keep modules reviewable, cohesive, and
cost-effective for human contributors and AI coding agents to navigate.

The single source of truth for thresholds, classification rules, exclusions, and exceptions is
[`scripts/file-size-policy.json`](../../scripts/file-size-policy.json). Thresholds are changed there
without modifying the checker implementation.

## Physical line limits

All counts are physical lines, including comments and blank lines. Empty files have `0` lines;
`LF`, `CRLF`, and standalone `CR` terminators are counted consistently; files without a trailing
newline still count their final line.

| Category | Key | Warning | Hard limit |
| --- | --- | ---: | ---: |
| Rust implementation | `rust` | 1,500 | 2,000 |
| TypeScript / JavaScript | `ts_js` | 1,500 | 2,000 |
| Python | `python` | 1,500 | 2,000 |
| Type-only files | `types` | 400 | 500 |
| Test files | `tests` | 1,500 | 2,000 |
| Markdown documentation | `docs` | 1,200 | 1,500 |
| Agent instructions | `agent_instructions` | 400 | 500 |
| Configuration | `config` | 700 | 1,000 |

## Classification precedence

Every tracked and non-ignored untracked file is evaluated in this exact order:

1. **Exclusions** — never counted against limits:
   - Directory segments: `node_modules`, `target`, `dist`, `build`, `.git`, `coverage`, `.venv`,
     `venv`, `__pycache__`, `.pytest_cache`.
   - Path prefixes: `.myrid/cache/`, `.myrid/tmp/`.
   - Lockfiles: `Cargo.lock`, `package-lock.json`, `pnpm-lock.yaml`, `yarn.lock`, `poetry.lock`,
     `uv.lock`.
   - Binary extensions (images, archives, fonts, media, compiled objects) and any file containing a
     NUL byte (`0x00`).
2. **Agent instructions** (`agent_instructions`): `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`,
   `.github/copilot-instructions.md`, or Markdown files under `.agents/` or `.codex/`.
3. **Tests** (`tests`): any file under `tests/`, `test/`, `__tests__/`, or `fixtures/`, or matching
   `*.test.*`, `*.spec.*`, `*_test.rs`, `*_test.py`, or `test_*.py`. Test classification takes
   precedence over generic implementation and type-only classification.
4. **Type-only** (`types`): `.d.ts`, `.d.mts`, `.d.cts`, or `.ts`/`.mts`/`.cts` files under a
   `types/` directory segment.
5. **Configuration** (`config`): `.toml`, `.json`, `.jsonc`, `.yaml`, `.yml`, `.ini`, `.cfg`, or
   dotfiles `.editorconfig`, `.gitattributes`, `.gitignore`, `.prettierrc`, `.eslintrc`, `.env.example`.
6. **Markdown documentation** (`docs`): remaining `.md` and `.mdx` files.
7. **Rust implementation** (`rust`): `.rs` files not classified above.
8. **TypeScript / JavaScript** (`ts_js`): `.ts`, `.tsx`, `.mts`, `.cts`, `.js`, `.jsx`, `.mjs`,
   `.cjs` files not classified above.
9. **Python** (`python`): `.py` files not classified above.

### Ambiguous files

- Implementation files containing inline `#[cfg(test)] mod tests` remain classified as
  implementation (`rust`), because the majority of their responsibility is production logic.
- Files in `tests/` with non-code extensions (such as `tests/browser-smoke.html` or
  `crates/myrid-compiler/tests/golden/app.js`) classify as `tests`.
- Type-only test files (such as `foo.test.d.ts`) classify as `tests` because `tests` precedes
  `types`.
- Plain text files without a recognized category (such as `LICENSE`) are reported under
  `Unclassified` in the summary rather than silently assigned to an unrelated limit.

## Commands

Run the audit locally (zero extra dependencies; uses Node.js and `git ls-files`):

```sh
npm run check:file-sizes
```

Run unit tests for the checker itself:

```sh
npm run test:file-sizes
```

Exit codes:
- `0`: all inspected files are `OK`, `WARNING`, or within an explicit `EXCEPTION`.
- `1`: at least one file exceeds its hard limit or its exception `maxLines`.
- `2`: invalid CLI argument, malformed policy file, or `git ls-files` failure.

## Warning assessment and refactoring rule

- **Warnings** do not fail the command and do not trigger automatic splitting. Record an
  architectural assessment (single responsibility vs. distinct boundaries) before deciding to split.
- **Hard limits** fail the command. Refactor along real responsibility boundaries rather than
  slicing a cohesive file into arbitrary fragments. Preserve public APIs and behavior.

## Exceptions

Exceptions are stored in the `exceptions` array of `scripts/file-size-policy.json` and require:
- `path`: repository-relative path.
- `maxLines`: positive integer upper bound (still enforced as a hard failure if exceeded).
- `reason`: concise, specific justification.

No wildcard patterns are allowed. There are currently **no active exceptions** (`exceptions: []`).
