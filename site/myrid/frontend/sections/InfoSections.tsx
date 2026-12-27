import { LazySignalDemo } from "../components/LazySignalDemo";

export function WhySection() {
  return (
    <section className="content-section page-wrap" id="why" aria-labelledby="why-title">
      <div className="section-heading">
        <div className="section-index">01 <span>/</span> THE MOTIVATION</div>
        <div className="section-heading-copy">
          <p className="section-kicker">Why another framework?</p>
          <h2 id="why-title">The browser is capable.<br /><span>The tooling can be more deliberate.</span></h2>
          <p className="section-lede">
            Myrid explores a different division of responsibility: keep the authoring
            experience recognizable, move more project-wide understanding into the
            compiler, and let the browser run ordinary web assets.
          </p>
        </div>
      </div>

      <div className="motivation-panel">
        <div className="motivation-copy">
          <span className="panel-overline">THE QUESTION BEHIND MYRID</span>
          <h3>What if the build understood more of the application before it reached the browser?</h3>
          <p>
            A UI project is more than a collection of files. Components, imports,
            stylesheets, routes, and deferred features form a graph. Myrid is built
            around the idea that understanding that graph should be a first-class
            compiler responsibility — not an afterthought bolted onto the runtime.
          </p>
          <p>
            That does not mean hiding every decision in a black box. The goal is output
            that remains inspectable: HTML, CSS, JavaScript modules, and a manifest
            describing what was emitted.
          </p>
        </div>
        <div className="motivation-aside">
          <div className="quote-mark">“</div>
          <p>Do the project-wide analysis at build time. Keep browser work focused on the interface.</p>
          <span>MYRID DESIGN DIRECTION</span>
        </div>
      </div>

      <div className="principle-grid">
        <article className="principle-card">
          <span className="principle-number">01</span><div className="principle-symbol symbol-grid"><i /><i /><i /><i /></div>
          <h3>Compiler-first</h3><p>Rust tooling parses, validates, lowers, and plans the project graph before static assets are emitted.</p>
        </article>
        <article className="principle-card">
          <span className="principle-number">02</span><div className="principle-symbol symbol-pulse"><i /></div>
          <h3>Fine-grained by design</h3><p>Reactive dependencies target affected DOM nodes and effects. A virtual-DOM diff is not mandatory.</p>
        </article>
        <article className="principle-card">
          <span className="principle-number">03</span><div className="principle-symbol symbol-layers"><i /><i /><i /></div>
          <h3>Native delivery</h3><p>Builds are ordinary HTML, CSS, and native ES modules, ready for a static host or CDN.</p>
        </article>
        <article className="principle-card">
          <span className="principle-number">04</span><div className="principle-symbol symbol-boundary"><i /><i /></div>
          <h3>Clear boundaries</h3><p>The core stays backend-independent. Routing, networking, realtime, and UI are separate packages.</p>
        </article>
      </div>
      <div className="principle-footnote">
        <span className="footnote-icon">↳</span>
        <p>These are design goals, not a claim that every planned optimization or package feature is complete. Myrid is still pre-alpha.</p>
      </div>
    </section>
  );
}

export function ArchitectureSection() {
  return (
    <section className="content-section architecture-section page-wrap" id="architecture" aria-labelledby="architecture-title">
      <div className="section-heading">
        <div className="section-index">02 <span>/</span> THE ARCHITECTURE</div>
        <div className="section-heading-copy">
          <p className="section-kicker">From source to browser</p>
          <h2 id="architecture-title">A pipeline with<br /><span>separate responsibilities.</span></h2>
          <p className="section-lede">The compiler owns the project graph and code generation. The browser runtime owns reactive state, DOM updates, and lifecycle cleanup.</p>
        </div>
      </div>

      <div className="pipeline" aria-label="Myrid compilation pipeline">
        <article className="pipeline-step"><span className="pipeline-count">01</span><div className="pipeline-icon">TSX</div><h3>Author</h3><p>TypeScript, TSX, CSS, and project configuration.</p><span className="pipeline-tag">SOURCE</span></article>
        <div className="pipeline-arrow" aria-hidden="true">→</div>
        <article className="pipeline-step pipeline-active"><span className="pipeline-count">02</span><div className="pipeline-icon pipeline-rust">R</div><h3>Compile</h3><p>Rust parses, validates framework rules, lowers TSX, and analyzes dependencies.</p><span className="pipeline-tag">RUST TOOLCHAIN</span></article>
        <div className="pipeline-arrow" aria-hidden="true">→</div>
        <article className="pipeline-step"><span className="pipeline-count">03</span><div className="pipeline-icon pipeline-assets">⌘</div><h3>Emit</h3><p>HTML, hashed CSS and JS assets, plus a versioned manifest.</p><span className="pipeline-tag">STATIC OUTPUT</span></article>
        <div className="pipeline-arrow" aria-hidden="true">→</div>
        <article className="pipeline-step"><span className="pipeline-count">04</span><div className="pipeline-icon pipeline-browser">◎</div><h3>Run</h3><p>The browser loads native modules; the runtime updates owned DOM regions.</p><span className="pipeline-tag">BROWSER</span></article>
      </div>

      <div className="architecture-detail-grid">
        <article className="architecture-detail"><span className="detail-label">01 / THE COMPILER</span><h3>Understand before emitting</h3><p>The Rust workspace handles source parsing, Myrid JSX lowering, module and stylesheet graphs, asset planning, diagnostics, and manifest generation. TypeScript type-checking remains a separate step.</p><a href="https://github.com/Frank1o3/myrid/blob/main/docs/ARCHITECTURE.md">Read the architecture <span>↗</span></a></article>
        <article className="architecture-detail"><span className="detail-label">02 / THE RUNTIME</span><h3>Update what changed</h3><p>Signals and effects track dependencies. Component owners manage effects, listeners, child scopes, and cleanup so removed regions can release the resources they own.</p><a href="https://github.com/Frank1o3/myrid/tree/main/packages/myrid-runtime">Explore the runtime <span>↗</span></a></article>
        <article className="architecture-detail"><span className="detail-label">03 / THE DELIVERY</span><h3>Use the browser’s module system</h3><p>Project modules keep native ESM boundaries. Content fingerprints support long-lived asset caching; the manifest records module relationships and output hashes.</p><a href="https://github.com/Frank1o3/myrid/blob/main/docs/DEPLOYMENT.md">Read deployment notes <span>↗</span></a></article>
      </div>

      <div className="delivery-panel">
        <div><span className="panel-overline">MODULE DELIVERY</span><h3>One graph. Three loading strategies.</h3><p>Builds can schedule native module preloads eagerly, defer them until use, or choose adaptively from browser connection signals.</p></div>
        <div className="delivery-modes">
          <div><i className="mode-dot" /><strong>eager</strong><small>Preload known lazy modules</small></div>
          <div><i className="mode-dot mode-progressive" /><strong>progressive</strong><small>Load when a feature is used</small></div>
          <div><i className="mode-dot mode-adaptive" /><strong>adaptive</strong><small>Use available network signals</small></div>
        </div>
      </div>
    </section>
  );
}

export function PackagesSection() {
  return (
    <section className="content-section page-wrap" id="packages" aria-labelledby="packages-title">
      <div className="section-heading">
        <div className="section-index">03 <span>/</span> THE PACKAGE FAMILY</div>
        <div className="section-heading-copy">
          <p className="section-kicker">Small pieces, distinct jobs</p>
          <h2 id="packages-title">A framework is more<br /><span>than its runtime.</span></h2>
          <p className="section-lede">The runtime is the foundation; other browser capabilities stay optional and independently maintained.</p>
        </div>
      </div>

      <div className="package-grid">
        <article className="package-card package-featured"><div className="package-card-top"><span className="package-mark">R</span><span className="package-state">CORE PACKAGE</span></div><h3>@myrid/runtime</h3><p>Signals, computed values, effects, ownership, lifecycle cleanup, async resources, and targeted DOM operations.</p><div className="package-capabilities"><span>reactivity</span><span>DOM</span><span>lifecycle</span></div><a href="https://github.com/Frank1o3/myrid/tree/main/packages/myrid-runtime">Runtime source <span>↗</span></a></article>
        <article className="package-card"><div className="package-card-top"><span className="package-mark mark-router">↗</span><span className="package-state">OPTIONAL</span></div><h3>@myrid/router</h3><p>History-based navigation, nested layouts, route data, guards, and lazy route modules.</p><div className="package-capabilities"><span>navigation</span><span>lazy routes</span></div><a href="https://github.com/Frank1o3/myrid/tree/main/packages/myrid-router">Router source <span>↗</span></a></article>
        <article className="package-card"><div className="package-card-top"><span className="package-mark mark-client">↔</span><span className="package-state">OPTIONAL</span></div><h3>@myrid/client</h3><p>A typed wrapper around native Fetch for requests, response bodies, cancellation, timeouts, and uploads.</p><div className="package-capabilities"><span>HTTP</span><span>FormData</span></div><a href="https://github.com/Frank1o3/myrid/tree/main/packages/myrid-client">Client source <span>↗</span></a></article>
        <article className="package-card"><div className="package-card-top"><span className="package-mark mark-realtime">⌁</span><span className="package-state">OPTIONAL</span></div><h3>@myrid/realtime</h3><p>Reactive WebSocket and EventSource connections with owner cleanup and bounded reconnect behavior.</p><div className="package-capabilities"><span>WebSocket</span><span>SSE</span></div><a href="https://github.com/Frank1o3/myrid/tree/main/packages/myrid-realtime">Realtime source <span>↗</span></a></article>
        <article className="package-card"><div className="package-card-top"><span className="package-mark mark-ui">UI</span><span className="package-state">OPTIONAL</span></div><h3>@myrid/ui</h3><p>Composable controls for forms, navigation, menus, overlays, tables, and common interaction patterns.</p><div className="package-capabilities"><span>components</span><span>accessibility work</span></div><a href="https://github.com/Frank1o3/myrid/tree/main/packages/myrid-ui">UI source <span>↗</span></a></article>
      </div>
      <p className="package-note">These packages are developed in the repository and are not yet presented as stable, registry-published products. Their APIs and completeness levels are still evolving.</p>
    </section>
  );
}

export function StatusSection() {
  return (
    <section className="content-section status-section page-wrap" id="status" aria-labelledby="status-title">
      <div className="section-heading">
        <div className="section-index">04 <span>/</span> PROJECT STATUS</div>
        <div className="section-heading-copy">
          <p className="section-kicker">An honest snapshot</p>
          <h2 id="status-title">A working foundation.<br /><span>A lot left to build.</span></h2>
          <p className="section-lede">Myrid is actively developed, but it is not a stable framework release. This separates implemented foundations from work that remains.</p>
        </div>
      </div>

      <div className="status-banner"><i className="status-pulse" /><div><strong>EXPERIMENTAL / PRE-ALPHA</strong><p>Not recommended for production applications.</p></div><a href="https://github.com/Frank1o3/myrid/blob/main/README.md">Project README <span>↗</span></a></div>

      <div className="status-columns">
        <article className="status-column"><div className="status-column-heading"><span className="status-checkmark">✓</span><h3>Implemented foundations</h3></div><ul><li>Rust CLI and TSX compilation pipeline</li><li>Project module graph and native ESM output</li><li>CSS compilation, hashed assets, and manifest</li><li>Reactive runtime with owned cleanup</li><li>First-party router and browser package foundations</li><li>Init, check, development, and preview commands</li></ul></article>
        <article className="status-column status-building"><div className="status-column-heading"><span className="status-in-progress">↗</span><h3>Still evolving</h3></div><ul><li>Broader compiler optimization and export-level tree shaking</li><li>More complete UI and accessibility coverage</li><li>Deeper browser integration and stress testing</li><li>Package API completeness and compatibility review</li><li>Documentation, examples, and developer experience</li></ul></article>
      </div>

      <div className="status-links">
        <a href="https://github.com/Frank1o3/myrid/blob/main/docs/FRAMEWORK_COMPLETENESS.md">Frontend completeness matrix <span>↗</span></a>
        <a href="https://github.com/Frank1o3/myrid/blob/main/docs/ROADMAP.md">Implementation roadmap <span>↗</span></a>
        <a href="https://github.com/Frank1o3/myrid/blob/main/docs/DECISIONS.md">Architecture decisions <span>↗</span></a>
      </div>

      <div className="demo-section">
        <div className="demo-intro"><span className="section-kicker">SEE THE RUNTIME</span><h3>One signal.<br /><span>One targeted update.</span></h3><p>This small counter is a real Myrid component. Clicking it updates dependent text nodes without rerunning the entire component tree.</p><span className="demo-footnote">Loaded near the viewport. Its mounted owner is disposed when it leaves the viewing window.</span></div>
        <div className="demo-card"><div className="demo-card-heading"><span>INTERACTIVE EXAMPLE</span><span className="demo-card-code">01 / 01</span></div><LazySignalDemo /></div>
      </div>

      <div className="rendering-note"><span className="note-icon">⌁</span><p>Long sections use the browser’s <code>content-visibility</code> rendering hint. It can skip offscreen rendering work; it does not remove text from the DOM. Only the interactive demo is explicitly unmounted.</p></div>
    </section>
  );
}

export function GettingStartedSection() {
  return (
    <section className="content-section getting-started page-wrap" id="get-started" aria-labelledby="get-started-title">
      <div className="getting-started-panel">
        <div className="getting-started-copy">
          <div className="section-index">05 <span>/</span> EXPLORE THE PROJECT</div>
          <p className="section-kicker">Curious enough to inspect it?</p>
          <h2 id="get-started-title">Start with the source.<br /><span>Follow the compiler.</span></h2>
          <p>Myrid is open source and built in the open. Clone the repository to inspect the Rust workspace, browser packages, examples, tests, and architecture notes.</p>
          <a className="button button-primary" href="https://github.com/Frank1o3/myrid">Open the repository <span>↗</span></a>
        </div>
        <div className="install-card">
          <div className="install-card-top"><span>GETTING STARTED</span><span>SHELL</span></div>
          <pre><code><span className="shell-muted"># Clone the project</span>
            <span className="shell-prompt">$</span> git clone https://github.com/Frank1o3/myrid.git
            <span className="shell-prompt">$</span> cd myrid

            <span className="shell-muted"># Install the CLI from the checkout</span>
            <span className="shell-prompt">$</span> cargo install --path crates/myrid-cli

            <span className="shell-muted"># Create and run an application</span>
            <span className="shell-prompt">$</span> myrid init my-app
            <span className="shell-prompt">$</span> cd my-app
            <span className="shell-prompt">$</span> npm install
            <span className="shell-prompt">$</span> myrid dev</code></pre>
          <div className="install-card-bottom"><i /> Requires Rust and Node.js</div>
        </div>
      </div>
    </section>
  );
}
