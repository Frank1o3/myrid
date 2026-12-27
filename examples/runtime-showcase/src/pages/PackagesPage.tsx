import { PackageCard, PageIntro } from "../components/SiteChrome";

export function PackagesPage() {
  return (
    <div className="page page-inner">
      <PageIntro eyebrow="THE PACKAGE ECOSYSTEM / 02" title="One framework. Five focused packages." description="Myrid keeps browser capabilities separate so applications can compose only what they use. The runtime is the foundation; everything else is an optional layer." />
      <section className="package-grid-section">
        <div className="package-grid">
          <PackageCard name="@myrid/runtime" category="FOUNDATION" mark="R" featured description="Signals, computed values, effects, batching, resources, component ownership, lifecycle cleanup, and direct DOM operations." detail="Native browser ESM · no runtime dependencies" />
          <PackageCard name="@myrid/router" category="NAVIGATION" mark="N" description="History API navigation, nested layouts, route parameters, query and hash state, guards, loaders, and lazy route modules." detail="Built on @myrid/runtime" />
          <PackageCard name="@myrid/client" category="HTTP" mark="C" description="A typed fetch client with URL and query helpers, response parsing, cancellation, timeouts, and structured errors." detail="Built on native fetch" />
          <PackageCard name="@myrid/realtime" category="REALTIME" mark="↗" description="Reactive WebSocket and EventSource connections with bounded reconnect behavior and owner-aware cleanup." detail="Native WebSocket + EventSource" />
          <PackageCard name="@myrid/ui" category="INTERFACE" mark="U" description="Accessible interface primitives for actions, forms, menus, overlays, navigation, tables, and theme tokens." detail="Built on native semantic elements" />
        </div>
      </section>
      <section className="package-note"><span className="note-mark">i</span><div><h2>Optional means optional.</h2><p>This showcase imports only <code>@myrid/runtime</code>. The other package names are documentation, not dependencies in this page's graph.</p></div></section>
    </div>
  );
}
