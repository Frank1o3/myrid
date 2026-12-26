# Myrid — Revised Product Direction and Master Implementation Prompt

> **Purpose:** This document supersedes the original Milestone 1-only instructions in `IMPLEMENTATION_PROMPT.md`. It defines Myrid's product direction, architecture boundaries, target capabilities, project scaffolding, implementation priorities, and engineering rules. It is a long-term specification, not an instruction to implement every subsystem in one coding session.
>
> **Current-state rule:** The repository's actual code, tests, and current documentation are the source of truth for what exists today. This document describes the intended direction. Never report a planned capability as implemented.

## 1. Mission and product identity

Myrid means **Modular Yet Reactive Interface Development**.

Myrid is a compiler-first web application framework. Developers write standard TypeScript and standard TSX. The Myrid compiler, written in Rust, owns Myrid-specific component semantics, static analysis, lowering, dependency planning, optimization, asset generation, and diagnostics. The browser receives ordinary HTML, CSS, JavaScript ES modules, and optional WebAssembly modules.

Myrid should make it easier to build readable, maintainable, interactive web applications without requiring developers to assemble a large collection of unrelated tools or manually handle every low-level implementation detail.

The objective is not to copy React or to claim that Myrid is universally better than an established framework. Myrid should provide a distinct, measurable alternative with:

- familiar TypeScript and TSX authoring;
- explicit component, data-flow, event, lifecycle, and networking behavior;
- compiler-generated, targeted DOM updates rather than mandatory virtual-DOM reconciliation;
- small, first-party browser runtime code;
- static-first single-page application output and native browser module loading;
- first-party networking and optional backend integrations;
- optional Wasm-backed rendering and compute modules;
- inspectable compiler decisions, actionable diagnostics, and predictable output.

### Product principles

1. **Explicitness:** The code should make important behavior understandable. Prefer explicit data flow, lifecycle, routing, network responses, and component contracts over implicit framework magic.
2. **Native web platform first:** Use browser DOM, events, Fetch, WebSocket, EventSource, Streams, CSS, ES modules, Canvas, WebGL, and WebGPU where appropriate. Do not recreate browser capabilities without a demonstrated reason.
3. **Compiler ownership:** The compiler should perform repetitive work, apply safe optimizations, explain important decisions, and preserve observable program behavior.
4. **Progressive complexity:** Ordinary applications should not need Rust, Wasm, custom compiler directives, or advanced configuration. Specialized capabilities should be opt-in.
5. **Backend independence:** A Myrid frontend must be deployable as static files behind Nginx, a CDN, or another static host. FastAPI is a first-class optional integration, never a runtime requirement.
6. **Asynchronous by design:** Network and streaming APIs should be Promise-compatible, cancellable, typed, and integrated with component ownership and cleanup. Do not prohibit `async`/`await`; support both `await` and Promise chaining.
7. **Inspectable and testable:** Generated code, compiler transformations, dependency graphs, asset decisions, and optimization diagnostics should be inspectable.
8. **Evidence over marketing:** Do not claim superior performance, lower memory use, or production readiness without reproducible measurements and documented limits.

## 2. Language and execution model

### 2.1 Application authoring: TypeScript and TSX

- Use standard `.ts` and `.tsx` syntax and the standard TypeScript JSX grammar.
- Myrid owns the component model, JSX types, lowering, runtime contracts, and browser behavior.
- Do not generate React calls, depend on React, or promise React compatibility.
- Do not invent a replacement HTML/JavaScript language or a second mandatory application language.
- Keep TypeScript type-checking distinct from parsing and transformation. Reuse the TypeScript toolchain for full type semantics rather than attempting to recreate the complete TypeScript type system in Rust.
- Standard editor tooling should continue to work. Myrid-specific editor tooling should extend it rather than replace all TypeScript functionality.
- TSX is TypeScript with JSX syntax; CSS remains CSS, usually imported from stylesheets. Do not describe TSX as literally containing all of HTML, CSS, and JavaScript in one language.

### 2.2 Compiler implementation

- The compiler remains Rust-based.
- Preserve the existing Oxc-based parsing and transformation approach unless measured maintenance, compatibility, or correctness evidence justifies a change.
- Keep a typed, testable internal representation between parsing/semantic analysis and code generation. This is compiler IR, not browser bytecode and not a user-facing VM.
- Keep compiler stages and optimizations independently testable.
- Prefer small, documented compiler APIs and typed internal data over broad, arbitrary plugin hooks.

### 2.3 Browser runtime

- Keep the browser runtime small and first-party JavaScript/TypeScript.
- Continue using fine-grained reactivity and targeted native DOM updates as the default rendering model.
- Do not introduce a mandatory virtual DOM.
- Preserve deterministic component ownership, listener disposal, effect cleanup, child cleanup, error rollback, and idempotent disposal.
- Browser packages must not depend on Node.js APIs.
- Do not make normal DOM work depend on WebAssembly.

## 3. Compiler directives and optimization controls

Myrid should provide a **small, declarative, typed compiler-directive system**, not a second general-purpose programming language.

The compiler has default behavior for normal source code. Developers use directives only when they have a concrete reason to adjust a specific compiler decision, request a supported lowering strategy, preserve an interop boundary, or disable an optimization that is unsuitable for a particular site.

Potential directive categories:

- optimization controls: enable, disable, or constrain a named optimization;
- lowering controls: select a documented alternative for a supported element, component, or function;
- interoperability controls: preserve an externally observable binding, instance, or export;
- diagnostics controls: request useful explanations or stricter checks where appropriate.

### Required rules

- Do not introduce Lua, Luau, or another mandatory metadata scripting language at this stage.
- Do not allow arbitrary directive code to execute inside the compiler process.
- Directives must be typed, versioned, documented, scope-aware, and validated.
- Invalid, conflicting, unsupported, or misspelled directives must produce source-located diagnostics.
- Define scope explicitly: project, module, component, element, function, or import.
- Do not silently change unrelated application semantics.
- Provide an explanation of the compiler behavior selected by a directive.
- Preserve ordinary TSX behavior when no directive is present.
- Choose the concrete syntax only after testing a small end-to-end example. Candidate forms include TSX attributes for element-level behavior and JSDoc-style annotations for declaration-level behavior. Do not prematurely design an extensive custom grammar.

**Correctness rule:** If an optimization changes observable application behavior contrary to the documented language semantics, treat that as a compiler bug. A directive may let developers select a valid alternative or disable a valid optimization; it must not become a workaround requirement for compiler miscompilation.

A GitHub issue describing a missing optimization or alternative behavior should be triaged as one of: compiler bug, missing generally useful optimization, supported alternative behavior, or application-specific requirement. Prefer general compiler improvements when safe; retain explicit per-site controls when two legitimate behaviors need to coexist.

## 4. WebAssembly integration

Wasm is an optional execution target for specialized computation and rendering. It is not a replacement for the DOM, CSS, JavaScript, or the default component runtime.

### 4.1 Intended workloads

Good candidates include:

- 3D scene calculations and rendering support;
- particle systems and procedural graphics;
- simulations and physics;
- image, audio, and video processing;
- large data transformations and other compute-heavy tasks.

Use Canvas, WebGL, or WebGPU for graphics presentation as appropriate. Wasm performs computation and interacts with browser APIs through explicit host interfaces and bindings. Wasm itself does not directly manipulate the browser DOM or provide a graphics API.

Ordinary buttons, textboxes, forms, links, menus, tables, and accessible interface controls should remain native DOM elements by default. A custom graphics widget may use Canvas/Wasm, but it must define keyboard, focus, accessibility, fallback, and disposal behavior when it replaces or visually represents interactive UI.

Do not pursue a full arbitrary TSX-to-Wasm application backend as part of the initial product. Keep it as a separate research direction unless a concrete requirement and viable browser-interoperability design justify it.

### 4.2 Package model

Support two ways to consume Wasm modules:

1. **Installed packages:** npm-compatible packages ship a precompiled `.wasm` asset, a browser-compatible JavaScript/TypeScript interface, TypeScript declarations, and Myrid-specific metadata where needed. Application developers do not need Rust installed merely to consume a precompiled package.
2. **In-house modules:** developers keep Rust source in their project, compile it to Wasm through the Myrid CLI/toolchain, and provide or generate a typed JavaScript-facing interface.

A package may conceptually contain:

```text
@myrid/example/
├── package.json
├── myrid.wasm.json       # optional Myrid module metadata
├── dist/
│   ├── index.js          # browser-facing JavaScript adapter
│   ├── index.d.ts        # TypeScript declarations
│   └── module.wasm       # precompiled WebAssembly binary
└── src/                  # optional source, not required by consumers
```

Do not require a package to publish Rust source. Resolve packages through standard package metadata and exports. Do not invent a second package manager.

### 4.3 Local project modules

A project may keep modules under `wasm/modules/`. Each module should have its own Rust crate and a documented Myrid-facing interface/manifest. A root Cargo virtual workspace may group these local crates and centralize versions for dependencies shared by those modules.

Important distinction: the application's root `Cargo.toml` is **not** what gives the Myrid compiler WebAssembly support. The Myrid compiler/toolchain owns the build integration. An application Cargo workspace is useful only for building and sharing dependencies between the application's own Rust/Wasm crates. Keep the compiler's Rust dependencies separate from the user's application workspace.

Do not require Rust or Cargo for ordinary TSX-only projects or for consuming packages that already ship compiled Wasm.

### 4.4 Browser-facing interface and compiler integration

Use a typed JavaScript/TypeScript interface as the boundary between TSX and Wasm. The compiler should understand the package/module metadata sufficiently to:

- resolve the module and its browser adapter;
- include the correct `.wasm` asset in the dependency graph and manifest;
- deduplicate shared module dependencies;
- include only reachable modules where this can be proven safe;
- support eager or lazy loading according to application usage and delivery strategy;
- preserve initialization, error, memory, and disposal behavior;
- retain TypeScript declarations and useful editor diagnostics;
- produce stable, inspectable asset references.

Do not blindly rewrite arbitrary TypeScript function calls into raw Wasm exports. The JavaScript adapter owns conversions, module initialization, memory handling, and browser host calls. Optimize the adapter and loading path only where semantics are preserved.

Avoid high-frequency, fine-grained JS/Wasm boundary crossings. Prefer batched data transfer, typed arrays, and well-defined interfaces for render loops.

Evaluate appropriate tooling such as `wasm-bindgen` and its generated browser bindings before implementing a custom binding generator. Compare the plain WebAssembly JavaScript API, wasm-bindgen-based modules, and any relevant component-model/WIT approach before freezing a long-term ABI. Do not assume WASI alone supplies browser APIs.

### 4.5 Configuration and failure behavior

Provide a Wasm configuration section in the project configuration. At minimum, it should support enabling/disabling local Wasm compilation and defining the local module source directory. Keep advanced options limited until real use cases exist.

When Wasm is disabled:

- skip local Wasm compilation;
- do not emit Wasm assets that are not required;
- report a clear diagnostic if reachable application code requires a disabled Wasm module;
- never silently remove required functionality and emit a broken page.

A future optional-module API may offer an explicit JavaScript or CSS fallback. The fallback contract must be declared and tested.

### 4.6 Security

Do not claim that compiling to Wasm automatically makes source compilation safe. Cargo build scripts and procedural macros execute code during compilation. Local project code is a developer-controlled build input. Untrusted third-party source compilation requires a separate isolated build process with restricted filesystem, network, process, and resource access.

At runtime, expose only documented host capabilities to Wasm modules. Validate imports/exports, module versions, and resource limits where practical. Never describe the Wasm runtime as a complete security boundary without a threat model and tests.

## 5. Networking and asynchronous application model

Provide a small first-party browser communication package or runtime subsystem built on native APIs:

- Fetch for HTTP requests;
- WebSocket for bidirectional real-time communication;
- EventSource for Server-Sent Events;
- Streams APIs for streaming request/response processing.

Do not require Axios or a third-party HTTP client by default.

### API requirements

- Preserve native Promise interoperability: `.then()`, `.catch()`, and `.finally()` should work naturally.
- Support `async`/`await`; never force Promise chaining as the only valid style.
- Define typed request, response, status, and error contracts.
- Make HTTP status handling explicit. Do not confuse an HTTP 4xx/5xx response with a network-level Promise rejection without documenting that behavior.
- Support cancellation through `AbortSignal` or an equivalent interoperable interface.
- Integrate request and stream cleanup with Myrid component/effect ownership so disposed UI does not retain unnecessary operations.
- Prevent stale requests from updating a component after its owner is disposed or a newer request supersedes them.
- Support typed payload serialization and JSON parsing without hiding relevant errors.
- Provide a higher-level reactive resource abstraction for loading/data/error/reload states only after the lower-level Promise API is stable.

A request wrapper may offer status-specific handlers, but do not invent an entirely new Promise implementation. Any convenience methods must retain clear Promise semantics and compose predictably.

Distinguish browser communication from server webhooks. Webhooks are generally server-to-server notifications; browser-facing live updates normally use WebSocket or Server-Sent Events.

## 6. Backend and FastAPI integration

The frontend and compiler remain backend-independent. FastAPI is a first-class optional integration because it is a useful Python backend and OpenAPI provider, not because Myrid requires FastAPI hosting.

The integration should eventually provide:

- optional static SPA serving with correct route fallback rules;
- clear separation between frontend routes, API routes, and WebSocket paths;
- OpenAPI-based TypeScript types and typed client generation;
- endpoint request/response schemas and status handling;
- documented authentication and error mapping;
- examples for Nginx/CDN/static hosting as well as FastAPI hosting.

Use OpenAPI as the contract boundary rather than coupling the browser runtime directly to FastAPI internals. A frontend should use the same generated client whether the backend is FastAPI or another OpenAPI-compatible service.

Static asset requests must return real 404 responses when missing; they must not fall through to `index.html`. SPA fallback must apply only to appropriate document requests. Keep `/api` and `/ws` or other configured service paths out of the document fallback.

## 7. Styling and Tailwind

Preserve the existing Rust CSS pipeline and its Lightning CSS foundation unless evidence shows a better integration boundary.

Provide first-class, low-configuration Tailwind support. Target the current Tailwind CSS v4 line first, but verify current official package versions and integration guidance at implementation time.

- Prefer the official Tailwind integration/build interface rather than reimplementing Tailwind's scanner or utility generator.
- Tailwind should work from TSX class usage and CSS entrypoints without requiring users to manually configure a separate bundler.
- Integrate generated output into Myrid's stylesheet graph, asset hashing, manifest, and production/development build modes.
- Preserve ordinary CSS, CSS Modules, local asset URL handling, stylesheet ordering, and source diagnostics.
- Support user PostCSS plugins through an optional, documented integration path when there is a genuine need. PostCSS must not be mandatory merely to use Tailwind.
- Avoid duplicate transformations. Tailwind v4 already handles several CSS build concerns internally; verify its current behavior before adding redundant import or prefixing plugins.
- Document browser compatibility and any minimum browser requirements inherited from the selected Tailwind version.

Do not build a new utility CSS framework as part of Myrid.

## 8. Project initialization and repository layout

Provide `myrid init [project-name]`.

- With a project name, create a project directory under the current working directory.
- Without a project name, initialize the current directory.
- Detect existing files and preserve them. Never overwrite user content without an explicit force/overwrite option.
- Validate project names and report filesystem errors clearly.
- Provide a simple default frontend template. Advanced parts should be optional flags or follow-up CLI commands rather than forcing every developer to install Python and Rust.

Preferred conceptual project layout:

```text
my-project/
├── myrid.json                 # versioned project configuration + JSON Schema support
├── package.json               # JS tooling and installed browser-facing packages
├── tsconfig.json              # TypeScript/editor configuration
├── frontend/
│   ├── index.html
│   ├── public/
│   └── src/
│       ├── main.tsx
│       ├── app.tsx
│       ├── pages/
│       ├── components/
│       ├── styles/
│       └── assets/
├── wasm/                      # optional in-house Rust/Wasm source
│   └── modules/
│       └── example/
│           ├── Cargo.toml
│           ├── myrid.wasm.json
│           └── src/lib.rs
├── backend/                   # optional backend source
│   └── fastapi/                # only when FastAPI template is selected
├── tests/
├── Cargo.toml                 # only when local Rust/Wasm crates need a workspace
└── .gitignore
```

The layout is a target, not a requirement to create empty directories or files. Prefer commands such as `myrid wasm init <module-name>` and `myrid init --backend fastapi` to add optional subsystems. If the default template includes a Wasm example, clearly mark it optional and ensure a TSX-only build does not require Rust to be installed.

The root Cargo workspace, when present, groups only the application's local Rust/Wasm crates. It may centralize shared versions across those modules. It must not mix the Myrid compiler's own crates into the user's application workspace.

### Configuration format migration

Use `myrid.json` as the canonical configuration file for newly initialized projects, with a published JSON Schema for editor completion and validation. The current repository uses `myrid.toml`; preserve it as a legacy format during migration. Define explicit detection and precedence rules, provide a migration path, and do not allow two configuration files to silently disagree. Existing projects and examples must continue to build during the compatibility period. Record the schema version and the planned deprecation policy in a decision record. Do not maintain two independent configuration systems indefinitely.

## 9. CLI and developer experience

The CLI should grow deliberately. Target commands include:

- `myrid init [project-name]` — scaffold a project;
- `myrid dev` — development server, watching, incremental compilation, and eventually HMR;
- `myrid build` — deterministic production build;
- `myrid check` — Myrid diagnostics and integrated TypeScript checking;
- `myrid wasm init <module-name>` — scaffold a local Wasm module;
- `myrid wasm build` — build local Wasm modules when enabled.

Only expose commands once they work and are documented. Do not add placeholder commands that print success without performing their advertised behavior.

Developer tooling should include:

- TypeScript language service compatibility;
- Myrid-specific diagnostics and IntelliSense;
- formatting and linting rules once syntax/semantics stabilize;
- source maps and generated-code inspection;
- compiler explanations for optimization and directive decisions;
- development server and incremental rebuilds;
- accessible error messages and actionable suggestions.

Prefer a small Myrid language server or editor extension for Myrid-specific features. Do not replace standard TypeScript support unnecessarily.

## 10. Component and application capabilities

Build a practical foundation for complete web applications. Prioritize correctness, consistency, accessibility, and composability over a large catalogue of proprietary components.

Core framework capabilities should include:

- component composition and typed properties;
- clear state and reactive update semantics;
- conditional rendering and keyed lists;
- fragments/multiple roots and named slots when semantics are designed;
- lifecycle and cleanup;
- routing, nested layouts, parameters, not-found behavior, navigation, and lazy route loading;
- forms, validation integration, and accessible native controls;
- error boundaries or a clearly specified equivalent;
- lazy resources and loading/error UI;
- CSS, CSS Modules, Tailwind, static assets, and fonts;
- testing utilities and browser-level examples.

A charting library, icon library, animation library, 3D engine, and large component library should be optional packages or integrations unless a small first-party primitive is clearly justified. Do not turn the core framework into a collection of unrelated features.

## 11. Performance, correctness, and release requirements

- Benchmark real browser behavior, not only generated file sizes.
- Measure initial load, route transitions, interactive readiness, memory use, update cost, Wasm startup, JS/Wasm boundary overhead, and network behavior where relevant.
- Compare against reasonable baselines using documented hardware, browser versions, data, and methodology.
- Report trade-offs and known limitations; do not cherry-pick benchmarks.
- Test compiler transformations for semantic equivalence and failure cases.
- Test component lifecycle, cleanup, route changes, cancellation, and asynchronous races in real browsers.
- Test Wasm package resolution, loading failure, version mismatch, disabled builds, and disposal.
- Test static hosting, correct 404 behavior, cache headers, and base paths.
- Maintain a declared browser support policy.
- Add CI for formatting, linting, tests, build checks, and repository policies before public stable releases.
- Keep dependency licenses and notices accurate.

Do not describe Myrid as production-ready until the project has a release process, documented compatibility policy, comprehensive tests, security review, reproducible builds, and a demonstrated migration/support policy.

## 12. Maintainer-led, AI-assisted development transparency

Myrid's product direction, architectural decisions, prioritization, acceptance criteria, and project ownership are maintainer-led. AI-assisted coding tools may be used to help with implementation, analysis, tests, and documentation.

Be transparent about this process without using dismissive labels such as "vibe-coded" and without implying that every line was written manually by the maintainer. The repository should explain that AI assistance is part of the development workflow and that changes are reviewed and validated under the project's normal engineering standards.

Do not claim that AI-generated code has been reviewed, tested, or validated unless those actions actually occurred. Human responsibility for architecture, review, security, and releases remains explicit.

## 13. Existing repository state and migration rules

The repository already contains a meaningful compiler/runtime foundation. The README and roadmap currently document implemented work through Milestone 8 and partial Milestone 9 work. Verify this against the actual code and tests before relying on it.

Known documented foundation includes the Rust CLI/compiler, Oxc-based TSX lowering, first-party reactive runtime and ownership, project graph and native ES module output, CSS compilation/CSS Modules, SPA routing, manifest generation, and static deployment examples.

Do not rewrite or reimplement existing working subsystems to fit this prompt. Do not assume that all architecture diagrams or roadmap entries are fully implemented. Verify every capability in source and tests.

The current documentation identifies important gaps, including general npm package resolution, integrated type checking, development server/watch/incremental builds, editor tooling, first-party networking, official FastAPI/OpenAPI integration, and browser performance benchmarks. Reconfirm the current state before planning work.

Preserve Git history, current branch, user edits, and uncommitted changes. Never run `git init`, reset history, force-push, delete `.git`, or use destructive cleanup commands. Inspect `git status` and the repository tree before any modifications.

## 14. Roadmap policy

Do not implement the entire vision in one task. Maintain milestone-based development with a runnable, tested result at the end of each milestone.

A suggested ordering, subject to repository audit and recorded decisions:

1. Finish current adaptive-delivery milestone with reproducible browser benchmarks and semantic guarantees.
2. Establish project initialization, npm package resolution, a reliable development server, file watching, incremental rebuilds, and integrated checking.
3. Integrate Tailwind into the existing CSS pipeline and validate CSS Modules/assets/order.
4. Design and implement the first-party asynchronous networking API, cancellation, ownership integration, and reactive resources.
5. Build the optional OpenAPI/FastAPI integration while preserving static-host independence.
6. Establish the Wasm package contract, local Rust module workflow, typed adapters, asset graph integration, configuration, and lifecycle management.
7. Complete core application capabilities, accessibility, editor tools, tests, documentation, release automation, and ecosystem examples.

Reorder phases when dependency analysis or actual project evidence requires it. Record the reasoning in `docs/DECISIONS.md`. Do not silently skip unfinished acceptance criteria. Do not start a later subsystem while a foundational dependency is unstable.

## 15. Required workflow for every agent task

1. Read `AGENTS.md`, `README.md`, `docs/ARCHITECTURE.md`, `docs/DECISIONS.md`, `docs/ROADMAP.md`, and the relevant source/tests.
2. Inspect `git status`, the current branch, project tree, Cargo/npm/Python manifests, and existing conventions.
3. Identify what is implemented, partial, planned, or broken. Do not infer implementation from documentation alone.
4. State the task's scope, dependencies, affected files, acceptance criteria, and risks before making broad changes.
5. Implement one coherent vertical slice. Avoid speculative abstractions and empty scaffolding.
6. Add tests at the right levels: unit, compiler integration, runtime, and browser tests where appropriate.
7. Run relevant formatters, linters, type checks, tests, and builds. Report exact commands and results; disclose anything not run.
8. Update the architecture/decision/roadmap documentation when behavior or project direction changes.
9. Inspect the final diff for accidental changes, generated files, stale documentation, and untested claims.
10. Report implementation, limitations, compatibility implications, security notes, and the smallest next step.

### Dependency rules

- Verify current versions, maintenance status, Rust MSRV, browser compatibility, licensing, and security posture before adding dependencies.
- Prefer established libraries and standards over implementing complex parsers, language services, graphics interfaces, or package managers from scratch.
- Avoid pulling Node.js into the browser runtime.
- Distinguish build-time dependencies from browser runtime dependencies.
- Do not add a dependency solely because it is popular; explain the actual capability it provides.

### Scope rules

- A request to update architecture does not authorize implementation of every planned feature.
- A feature request should result in a small vertical slice with tests and documentation.
- Do not break existing examples or public APIs without a recorded migration plan.
- Do not add multiple authoring languages when TSX plus optional Rust/Wasm already covers the intended product model.
- Do not build arbitrary user-executable compiler plugins as a shortcut for typed directives.
- Do not promise security isolation, browser support, performance, or production readiness without evidence.

## 16. First task after adopting this prompt

Before implementing new product features:

1. Audit the current repository and reconcile this specification with actual code, tests, and the current documentation.
2. Replace the old Milestone 1-only contents of `IMPLEMENTATION_PROMPT.md` with the adopted master prompt, preserving any repository-specific safety instructions that remain valid.
3. Update `README.md`, `docs/ARCHITECTURE.md`, `docs/DECISIONS.md`, and `docs/ROADMAP.md` so they distinguish current implementation from target architecture and future milestones.
4. Add decision records for project layout/configuration, compiler directives, networking semantics, and Wasm package integration. Mark unresolved details provisional rather than silently deciding them.
5. Produce a concise implementation plan with dependencies and acceptance criteria.
6. Do not start implementing all roadmap items in this documentation-alignment task. Begin the next feature only when it is separately scoped.

The objective is a coherent, maintainable framework whose defaults are carefully designed and whose advanced capabilities are optional, typed, inspectable, and tested.
