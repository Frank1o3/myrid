import "./styles.css";
import { signal } from "@myrid/runtime";

const codeSnippet = [
  "import { signal } from '@myrid/runtime';",
  "",
  "const count = signal(0);",
  "",
  "function increment() {",
  "  count.update((value) => value + 1);",
  "}",
].join("\n");

function BrandMark() {
  return (
    <span className="brand-mark" aria-hidden="true">
      <span />
      <span />
      <span />
    </span>
  );
}

function HeroPreview() {
  return (
    <div className="hero-visual" aria-label="Illustrative application workspace preview">
      <div className="visual-glow visual-glow-one" aria-hidden="true" />
      <div className="visual-glow visual-glow-two" aria-hidden="true" />
      <div className="floating-chip floating-chip-top">
        <span className="chip-pulse" />
        SIGNAL CONNECTED
      </div>
      <div className="preview-window">
        <div className="window-bar">
          <div className="window-controls" aria-hidden="true">
            <span />
            <span />
            <span />
          </div>
          <span className="window-title">myrid / workspace</span>
          <span className="window-status">LOCAL</span>
        </div>
        <div className="preview-layout">
          <aside className="preview-sidebar" aria-hidden="true">
            <div className="mini-brand">m.</div>
            <span className="sidebar-icon sidebar-icon-active">⌂</span>
            <span className="sidebar-icon">▦</span>
            <span className="sidebar-icon">⌘</span>
            <span className="sidebar-icon">⚙</span>
            <div className="sidebar-avatar">A</div>
          </aside>
          <div className="preview-content">
            <div className="preview-overline">YOUR WORKSPACE <span> / OVERVIEW</span></div>
            <div className="preview-title-row">
              <div>
                <p className="preview-greeting">Good morning, Alex.</p>
                <p className="preview-subtitle">A clear view of what is moving.</p>
              </div>
              <span className="preview-date">TODAY <b>↗</b></span>
            </div>
            <div className="preview-stat-grid">
              <div className="preview-stat">
                <span>ACTIVE COMPONENTS</span>
                <strong>28</strong>
                <small><i /> All systems ready</small>
              </div>
              <div className="preview-stat preview-stat-accent">
                <span>LIVE SIGNALS</span>
                <strong>1,204</strong>
                <small>↑ 12% this week</small>
              </div>
            </div>
            <div className="preview-lower-grid">
              <div className="preview-chart-card">
                <div className="chart-heading">
                  <span>Reactive activity</span>
                  <small>LAST 7 DAYS</small>
                </div>
                <div className="chart-bars" aria-hidden="true">
                  <span className="chart-bar bar-one" />
                  <span className="chart-bar bar-two" />
                  <span className="chart-bar bar-three" />
                  <span className="chart-bar bar-four" />
                  <span className="chart-bar bar-five" />
                  <span className="chart-bar bar-six" />
                  <span className="chart-bar bar-seven" />
                </div>
                <div className="chart-labels"><span>MON</span><span>WED</span><span>FRI</span><span>SUN</span></div>
              </div>
              <div className="preview-activity">
                <div className="chart-heading"><span>Recent activity</span><small>LIVE</small></div>
                <div className="activity-row"><i className="activity-dot dot-violet" /><span>State updated</span><b>now</b></div>
                <div className="activity-row"><i className="activity-dot dot-mint" /><span>View mounted</span><b>2m</b></div>
                <div className="activity-row"><i className="activity-dot dot-orange" /><span>Effect cleaned</span><b>5m</b></div>
              </div>
            </div>
          </div>
        </div>
      </div>
      <div className="floating-chip floating-chip-bottom">
        <span className="chip-check">✓</span>
        DOM UPDATED
      </div>
    </div>
  );
}

function FeatureCards() {
  return (
    <div className="feature-grid">
      <article className="feature-card feature-card-violet">
        <div className="feature-card-top"><span>01 / REACTIVITY</span><span className="feature-symbol symbol-orbit" aria-hidden="true" /></div>
        <h3>Only update<br />what depends on it.</h3>
        <p>Signals and computed values keep updates close to the data that changed. No mandatory virtual DOM pass.</p>
        <a href="#runtime-demo" className="feature-link">See signals in action <span>↗</span></a>
      </article>
      <article className="feature-card feature-card-mint">
        <div className="feature-card-top"><span>02 / OWNERSHIP</span><span className="feature-symbol symbol-stack" aria-hidden="true" /></div>
        <h3>Make lifetimes<br />explicit.</h3>
        <p>Effects, listeners, nested scopes, and cleanups are owned and released in a predictable order.</p>
        <a href="#architecture" className="feature-link">Explore the model <span>↗</span></a>
      </article>
      <article className="feature-card feature-card-orange">
        <div className="feature-card-top"><span>03 / PLATFORM</span><span className="feature-symbol symbol-spark" aria-hidden="true" /></div>
        <h3>Stay close to<br />the browser.</h3>
        <p>Build on native DOM, events, and ES modules instead of adding another platform between you and the web.</p>
        <a href="#architecture" className="feature-link">See the foundations <span>↗</span></a>
      </article>
    </div>
  );
}

function SignalPlayground() {
  const count = signal(6);

  return (
    <section id="runtime-demo" className="signal-section">
      <div className="section-heading section-heading-light">
        <p className="section-eyebrow"><span>TRY THE RUNTIME</span> / 01</p>
        <h2>A tiny change.<br /><span>A focused update.</span></h2>
        <p>Click the button. The signal changes, and only the DOM expressions that read it need to react.</p>
      </div>
      <div className="signal-demo">
        <div className="signal-demo-copy">
          <div className="demo-label"><span className="chip-pulse" /> LIVE SIGNAL <span className="demo-label-muted">count</span></div>
          <div className="signal-number" aria-live="polite">{count.get().toString().padStart(2, "0")}</div>
          <p className="signal-caption">
            {count.get() === 20
              ? "You reached the demo limit. Reset to start again."
              : "The current value is held in a Myrid signal."}
          </p>
          <div className="signal-actions">
            <button
              className="signal-button"
              type="button"
              onClick={() => count.update((value) => Math.min(20, value + 1))}
            >
              Update signal <span>↗</span>
            </button>
            <button className="signal-reset" type="button" onClick={() => count.set(6)}>Reset</button>
          </div>
          <p className="signal-footnote">No state library. No animation dependency. Just the runtime.</p>
        </div>
        <div className="signal-demo-visual">
          <div className="signal-visual-top"><span>DEPENDENCY VIEW</span><span className="visual-live">● TRACKING</span></div>
          <div className="dependency-node dependency-source">
            <span className="node-icon">S</span>
            <span><b>count</b><small>signal source</small></span>
            <strong>{count.get()}</strong>
          </div>
          <div className="dependency-line"><span /></div>
          <div className="dependency-node dependency-consumer">
            <span className="node-icon node-icon-soft">ƒ</span>
            <span><b>text node</b><small>subscribed consumer</small></span>
            <strong>↻</strong>
          </div>
          <div className="dependency-line dependency-line-muted"><span /></div>
          <div className="dependency-node dependency-consumer dependency-consumer-muted">
            <span className="node-icon node-icon-muted">◇</span>
            <span><b>unrelated UI</b><small>not subscribed</small></span>
            <strong>—</strong>
          </div>
          <div className="signal-visual-footer">
            <span>Updates since reset</span>
            <strong>{count.get() - 6} <small>/ 14</small></strong>
          </div>
          <progress className="signal-progress" max={20} value={count.get()} aria-label="Signal value" />
        </div>
      </div>
    </section>
  );
}

function ArchitectureSection() {
  return (
    <section id="architecture" className="architecture-section">
      <div className="architecture-copy">
        <p className="section-eyebrow"><span>SMALL BY DESIGN</span> / 02</p>
        <h2>The browser is<br />already powerful.</h2>
        <p>Myrid aims to add the pieces that help you build, not another layer you have to carry. The compiler handles the work before your code reaches the browser.</p>
        <a className="text-link" href="https://github.com/Frank1o3/myrid" target="_blank" rel="noreferrer">Explore the source <span>↗</span></a>
      </div>
      <div className="code-card">
        <div className="code-card-header">
          <div className="code-file"><span className="code-file-dot" /> counter.tsx</div>
          <span className="code-tag">TYPESCRIPT</span>
        </div>
        <pre><code>{codeSnippet}</code></pre>
        <div className="code-card-footer"><span className="code-check">✓</span> Native browser module <span className="code-footer-right">No virtual DOM</span></div>
      </div>
    </section>
  );
}

export function App() {
  return (
    <div id="top" className="page-shell">
      <header className="site-header">
        <a className="brand" href="#top" aria-label="Myrid home">
          <BrandMark />
          <span>myrid</span>
        </a>
        <nav className="main-nav" aria-label="Main navigation">
          <a href="#principles">Principles</a>
          <a href="#runtime-demo">Runtime demo</a>
          <a href="#architecture">Architecture</a>
        </nav>
        <a className="header-link" href="https://github.com/Frank1o3/myrid" target="_blank" rel="noreferrer">
          View on GitHub <span>↗</span>
        </a>
      </header>

      <main>
        <section className="hero">
          <div className="hero-copy">
            <p className="hero-eyebrow"><span className="eyebrow-pulse" /> A SMALLER CORE FOR THE WEB</p>
            <h1>Build for the<br /><span className="hero-gradient">interesting</span> parts.</h1>
            <p className="hero-description">Fine-grained reactivity, owned lifecycles, and native browser output. Myrid gives your ideas room to move without asking you to carry a whole universe of dependencies.</p>
            <div className="hero-actions">
              <a className="button button-primary" href="#runtime-demo">Explore the runtime <span>↗</span></a>
              <a className="button button-secondary" href="#principles">See what makes it different</a>
            </div>
            <div className="hero-signals">
              <span><i /> Native ES modules</span>
              <span><i /> Browser-first runtime</span>
              <span><i /> TypeScript + TSX</span>
            </div>
          </div>
          <HeroPreview />
          <div className="hero-bottomline"><span>MADE FOR THE OPEN WEB</span><span>MOVE WITH INTENTION <b>↘</b></span></div>
        </section>

        <div className="ticker" aria-label="Myrid framework principles">
          <div className="ticker-track" aria-hidden="true">
            <span>LESS OVERHEAD</span><i>✳</i><span>MORE CONTROL</span><i>✳</i><span>NATIVE OUTPUT</span><i>✳</i><span>FINE-GRAINED UPDATES</span><i>✳</i><span>LESS OVERHEAD</span><i>✳</i><span>MORE CONTROL</span><i>✳</i>
          </div>
        </div>

        <section id="principles" className="principles-section">
          <div className="section-heading">
            <p className="section-eyebrow"><span>THE FOUNDATION</span> / 00</p>
            <h2>Less machinery.<br /><span>More momentum.</span></h2>
            <p>A framework should make the hard parts easier, not make every part heavier. These are the ideas at the center of Myrid.</p>
          </div>
          <FeatureCards />
        </section>

        <SignalPlayground />
        <ArchitectureSection />

        <section className="closing-section">
          <div className="closing-orbit closing-orbit-one" aria-hidden="true" />
          <div className="closing-orbit closing-orbit-two" aria-hidden="true" />
          <p className="section-eyebrow"><span>THE NEXT ITERATION STARTS HERE</span></p>
          <h2>Build something<br /><span>worth exploring.</span></h2>
          <p>Start with the runtime. Add the packages your application actually needs.</p>
          <a className="button button-light" href="https://github.com/Frank1o3/myrid" target="_blank" rel="noreferrer">Explore Myrid on GitHub <span>↗</span></a>
        </section>
      </main>

      <footer className="site-footer">
        <a className="brand footer-brand" href="#top"><BrandMark /><span>myrid</span></a>
        <p>Modular Yet Reactive Interface Development.</p>
        <div className="footer-meta"><span>BUILT FOR THE WEB</span><a href="#top">BACK TO TOP ↑</a></div>
      </footer>
    </div>
  );
}
