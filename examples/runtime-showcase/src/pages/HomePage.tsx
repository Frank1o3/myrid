import { FeatureCard, PackageCard } from "../components/SiteChrome";
import { SignalPlayground } from "../components/SignalPlayground";
import { WorkspacePreview } from "../components/WorkspacePreview";

export function HomePage() {
  return (
    <div className="page page-home">
      <section className="hero">
        <div className="hero-copy">
          <p className="hero-eyebrow"><span className="eyebrow-pulse" /> A SMALLER CORE FOR THE WEB</p>
          <h1>Build for the<br /><span className="hero-gradient">interesting</span> parts.</h1>
          <p className="hero-description">Fine-grained reactivity, owned lifecycles, and native browser output. Myrid gives your ideas room to move without asking you to carry a universe of dependencies.</p>
          <div className="hero-actions"><a className="button button-primary" href="#/getting-started">Get started <span>↗</span></a><a className="button button-secondary" href="#/architecture">Explore the architecture</a></div>
          <div className="hero-signals"><span><i /> Native ES modules</span><span><i /> Browser-first runtime</span><span><i /> TypeScript + TSX</span></div>
        </div>
        <WorkspacePreview />
        <div className="hero-bottomline"><span>MADE FOR THE OPEN WEB</span><span>MOVE WITH INTENTION <b>↘</b></span></div>
      </section>
      <div className="ticker"><div className="ticker-track" aria-hidden="true"><span>LESS OVERHEAD</span><i>✳</i><span>MORE CONTROL</span><i>✳</i><span>NATIVE OUTPUT</span><i>✳</i><span>FINE-GRAINED UPDATES</span><i>✳</i><span>LESS OVERHEAD</span><i>✳</i></div></div>
      <section className="content-section">
        <div className="section-heading"><p className="section-eyebrow"><span>THE FOUNDATION</span> / 01</p><h2>Less machinery.<br /><span>More momentum.</span></h2><p>A framework should make the hard parts easier, not make every part heavier. These are the ideas at the center of Myrid.</p></div>
        <div className="feature-grid">
          <FeatureCard number="01" label="REACTIVITY" tone="violet" title="Only update what depends on it." description="Signals and computed values keep updates close to the data that changed. No mandatory virtual DOM pass." />
          <FeatureCard number="02" label="OWNERSHIP" tone="mint" title="Make lifetimes explicit." description="Effects, listeners, nested scopes, and cleanups are owned and released in a predictable order." />
          <FeatureCard number="03" label="PLATFORM" tone="orange" title="Stay close to the browser." description="Build on native DOM, events, and ES modules instead of adding another platform between you and the web." />
        </div>
      </section>
      <SignalPlayground />
      <section className="content-section package-preview-section">
        <div className="section-heading section-heading-row"><div><p className="section-eyebrow"><span>ONE ECOSYSTEM</span> / 02</p><h2>Small packages.<br /><span>Clear boundaries.</span></h2></div><a className="text-link" href="#/packages">Explore all packages <span>↗</span></a></div>
        <div className="package-preview-grid">
          <PackageCard name="@myrid/runtime" category="FOUNDATION" mark="R" featured description="Fine-grained state, effects, resources, and deterministic ownership." detail="The only package this showcase imports." />
          <PackageCard name="@myrid/router" category="NAVIGATION" mark="N" description="Native History API routing, nested routes, and lazy modules." detail="Install only when your app needs routing." />
          <PackageCard name="@myrid/ui" category="INTERFACE" mark="U" description="Accessible controls, forms, dialogs, menus, and theme tokens." detail="Optional components built on the runtime." />
        </div>
      </section>
      <section className="closing-section"><div className="closing-orbit closing-orbit-one" /><div className="closing-orbit closing-orbit-two" /><p className="section-eyebrow"><span>THE NEXT ITERATION STARTS HERE</span></p><h2>Build something<br /><span>worth exploring.</span></h2><p>Start with the runtime. Add the packages your application actually needs.</p><a className="button button-light" href="#/getting-started">Build with Myrid <span>↗</span></a></section>
    </div>
  );
}
