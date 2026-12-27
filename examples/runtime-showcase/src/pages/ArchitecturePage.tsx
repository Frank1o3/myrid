import { CodePanel, FeatureCard, PageIntro } from "../components/SiteChrome";

const pipeline = ["TypeScript / TSX / CSS", "        ↓", "Project discovery + analysis", "        ↓", "Intermediate representation", "        ↓", "Optimization + dependency graph", "        ↓", "Native browser assets"].join("\n");

export function ArchitecturePage() {
  return (
    <div className="page page-inner">
      <PageIntro eyebrow="ARCHITECTURE / 01" title="A compiler at the center. The browser at the edge." description="Myrid separates authoring, analysis, compilation, and runtime execution. Each layer has a focused job, and the browser receives ordinary web assets." />
      <section className="content-section inner-section">
        <div className="section-heading"><p className="section-eyebrow"><span>DESIGN PRINCIPLES</span> / 01</p><h2>Keep the boundaries<br /><span>easy to understand.</span></h2></div>
        <div className="feature-grid">
          <FeatureCard number="01" label="COMPILER" tone="violet" title="Analyze before runtime." description="The Rust toolchain owns parsing, JSX lowering, dependency analysis, output planning, and diagnostics." />
          <FeatureCard number="02" label="RUNTIME" tone="mint" title="Update the smallest thing." description="Signals, effects, and direct DOM operations keep reactive work close to the nodes that depend on it." />
          <FeatureCard number="03" label="OUTPUT" tone="orange" title="Ship native browser assets." description="The build emits HTML, CSS, JavaScript ES modules, and a manifest. No custom browser engine is involved." />
        </div>
      </section>
      <section className="architecture-detail">
        <div className="architecture-copy"><p className="section-eyebrow"><span>THE BUILD PIPELINE</span> / 02</p><h2>From source<br />to browser.</h2><p>The compiler turns a project graph into static assets. The browser then loads ordinary modules and uses native platform APIs.</p><a className="text-link" href="https://github.com/Frank1o3/myrid/tree/main/docs" target="_blank" rel="noreferrer">Read the engineering docs <span>↗</span></a></div>
        <CodePanel filename="build-pipeline.txt" language="PIPELINE" code={pipeline} note="Rust compiler · native ESM output" />
      </section>
      <section className="architecture-band"><div><p className="section-eyebrow"><span>THE BROWSER RUNTIME</span> / 03</p><h2>Lifecycle is part<br />of the design.</h2></div><p>Components create owned scopes. Event listeners, child components, and effects belong to those scopes. When a view leaves the page, its resources are released instead of being left behind.</p></section>
    </div>
  );
}
