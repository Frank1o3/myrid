export function HeroSection() {
  return (
    <section className="hero-section page-wrap" id="top" aria-labelledby="hero-title">
      <div className="hero-copy">
        <div className="eyebrow"><span className="eyebrow-dot" /> AN EXPERIMENT IN COMPILER-FIRST UI</div>
        <h1 id="hero-title">Build the interface.<span>Let the compiler shape the delivery.</span></h1>
        <p className="hero-description">
          Myrid is an experimental UI framework for building browser interfaces with
          modern TypeScript and standard TSX — then compiling them into ordinary,
          modular web assets.
        </p>
        <div className="hero-actions">
          <a className="button button-primary" href="#why">Explore the thinking <span aria-hidden="true">↓</span></a>
          <a className="button button-outline" href="https://github.com/Frank1o3/myrid">View source <span aria-hidden="true">↗</span></a>
        </div>
        <div className="hero-signals" aria-label="Project characteristics">
          <span><i className="signal-dot signal-lime" /> Rust compiler</span>
          <span><i className="signal-dot signal-blue" /> TypeScript + TSX</span>
          <span><i className="signal-dot signal-white" /> Native browser output</span>
        </div>
      </div>

      <div className="hero-art" aria-label="Illustration of TSX source becoming browser assets">
        <div className="orbit orbit-one" />
        <div className="orbit orbit-two" />
        <div className="code-window">
          <div className="window-bar">
            <div className="window-dots"><i /><i /><i /></div>
            <span>frontend / Counter.tsx</span>
            <span className="window-language">TSX</span>
          </div>
          <div className="code-body">
            <div className="code-line"><span className="line-no">01</span><span className="token-keyword">import</span> <span className="token-name">{"{ signal }"}</span> <span className="token-keyword">from</span> <span className="token-string">"@myrid/runtime"</span><span>;</span></div>
            <div className="code-line"><span className="line-no">02</span></div>
            <div className="code-line"><span className="line-no">03</span><span className="token-keyword">const</span> <span className="token-name">count</span> <span className="token-operator">=</span> <span className="token-function">signal</span><span>(0);</span></div>
            <div className="code-line"><span className="line-no">04</span></div>
            <div className="code-line"><span className="line-no">05</span><span className="token-keyword">function</span> <span className="token-function">Counter</span><span>() {"{"}</span></div>
            <div className="code-line"><span className="line-no">06</span>  <span className="token-keyword">return</span> <span className="token-punct">{"("}</span></div>
            <div className="code-line"><span className="line-no">07</span>    <span className="token-tag">{"<button>"}</span></div>
            <div className="code-line"><span className="line-no">08</span>      <span className="token-name">Count: count.get()</span></div>
            <div className="code-line"><span className="line-no">09</span>    <span className="token-tag">{"</button>"}</span></div>
            <div className="code-line"><span className="line-no">10</span>  <span className="token-punct">{")"}</span></div>
            <div className="code-line"><span className="line-no">11</span><span>{"}"}</span></div>
          </div>
          <div className="window-status">
            <span><i className="status-check" /> graph analyzed</span>
            <span>source → output</span>
          </div>
        </div>

        <div className="asset-stack">
          <div className="asset-card asset-html"><span className="asset-icon">H</span><div><strong>index.html</strong><small>static shell</small></div><span className="asset-check">✓</span></div>
          <div className="asset-card asset-css"><span className="asset-icon">#</span><div><strong>styles.*.css</strong><small>content-hashed</small></div><span className="asset-check">✓</span></div>
          <div className="asset-card asset-js"><span className="asset-icon">JS</span><div><strong>modules/*.js</strong><small>native ES modules</small></div><span className="asset-check">✓</span></div>
          <div className="asset-card asset-json"><span className="asset-icon">{"{}"}</span><div><strong>manifest.json</strong><small>build graph</small></div><span className="asset-check">✓</span></div>
        </div>
        <div className="hero-art-caption"><span className="caption-line" /> Rust compiler → browser-native output</div>
      </div>

      <div className="hero-bottom">
        <div className="hero-bottom-label">THE PROJECT IN ONE LINE</div>
        <p>Familiar authoring. Deliberate compilation. Native delivery.</p>
        <a href="#architecture" aria-label="Scroll to the architecture section">↓</a>
      </div>
    </section>
  );
}
