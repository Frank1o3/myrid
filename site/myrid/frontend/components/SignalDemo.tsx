import { signal } from "@myrid/runtime";

export function SignalDemo() {
  const count = signal(0);

  return (
    <div className="signal-demo">
      <div className="demo-topline">
        <span className="demo-live"><i className="live-dot" /> LIVE RUNTIME</span>
        <span className="demo-package">@myrid/runtime</span>
      </div>
      <div className="demo-readout">
        <span className="demo-readout-label">count.get()</span>
        <strong className="demo-value">{count.get()}</strong>
        <span className="demo-readout-caption">A signal updates its dependent nodes.</span>
      </div>
      <div className="demo-controls">
        <button className="button button-primary" type="button" onClick={() => count.update((value) => value + 1)}>
          Increment <span aria-hidden="true">＋</span>
        </button>
        <button className="button button-quiet" type="button" onClick={() => count.set(0)}>Reset</button>
      </div>
      <div className="demo-output">
        <i className="output-indicator" aria-hidden="true" />
        <span>Dependent text node updated</span>
        <strong>{count.get()}</strong>
      </div>
    </div>
  );
}
