import { signal } from "@myrid/runtime";

export function SignalPlayground() {
  const count = signal(6);
  return (
    <section className="signal-section">
      <div className="signal-copy">
        <p className="section-eyebrow"><span>TRY THE RUNTIME</span> / INTERACTIVE</p>
        <h2>A tiny change.<br /><span>A focused update.</span></h2>
        <p>Change the signal and watch its dependent DOM expressions update. The rest of the page stays where it is.</p>
        <div className="signal-number" aria-live="polite">{count.get().toString().padStart(2, "0")}</div>
        <p className="signal-caption">{count.get() === 20 ? "You reached the demo limit. Reset to start again." : "This value lives in a Myrid signal."}</p>
        <div className="signal-actions">
          <button className="button button-mint" type="button" onClick={() => count.update((value) => Math.min(20, value + 1))}>Update signal <span>↗</span></button>
          <button className="button button-quiet" type="button" onClick={() => count.set(6)}>Reset</button>
        </div>
      </div>
      <div className="signal-visual">
        <div className="signal-visual-top"><span>DEPENDENCY VIEW</span><span className="visual-live">● TRACKING</span></div>
        <div className="dependency-node dependency-source"><span className="node-icon">S</span><span><b>count</b><small>signal source</small></span><strong>{count.get()}</strong></div>
        <div className="dependency-line"><span /></div>
        <div className="dependency-node dependency-consumer"><span className="node-icon node-icon-soft">ƒ</span><span><b>text node</b><small>subscribed consumer</small></span><strong>↻</strong></div>
        <div className="dependency-line dependency-line-muted" />
        <div className="dependency-node dependency-consumer dependency-consumer-muted"><span className="node-icon node-icon-muted">◇</span><span><b>unrelated UI</b><small>not subscribed</small></span><strong>—</strong></div>
        <div className="signal-visual-footer"><span>Updates since reset</span><strong>{count.get() - 6} <small>/ 14</small></strong></div>
        <progress className="signal-progress" max={20} value={count.get()} aria-label="Signal value" />
      </div>
    </section>
  );
}
