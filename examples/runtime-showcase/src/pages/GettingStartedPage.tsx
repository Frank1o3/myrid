import { CodePanel, PageIntro } from "../components/SiteChrome";

const commands = ["git clone https://github.com/Frank1o3/myrid.git", "cd myrid", "npm install", "npx tsc --project examples/runtime-showcase/tsconfig.json", "cargo run -p myrid-cli -- build examples/runtime-showcase"].join("\n");
const config = ['entry = "src/main.tsx"', 'output = "dist"', "", "[build]", 'base = "/myrid/"', 'delivery = "adaptive"'].join("\n");

export function GettingStartedPage() {
  return (
    <div className="page page-inner">
      <PageIntro eyebrow="GETTING STARTED / 03" title="Build the showcase with Myrid." description="The repository contains the compiler, first-party packages, and this project website. The example stays close to the framework source so it can evolve with the compiler." />
      <section className="getting-started-grid">
        <div className="getting-started-copy"><p className="section-eyebrow"><span>FROM THE REPOSITORY ROOT</span> / 01</p><h2>Install, check,<br /><span>then build.</span></h2><p>Type checking is separate from the Rust build, so run both when changing TSX or its types.</p><CodePanel filename="terminal" language="SHELL" code={commands} note="Run from the repository root" /></div>
        <div className="getting-started-copy"><p className="section-eyebrow"><span>PROJECT CONFIGURATION</span> / 02</p><h2>One base path<br /><span>for GitHub Pages.</span></h2><p>The repository is published beneath <code>/myrid/</code>. The compiler uses that base for stylesheet, module, and asset URLs while keeping module imports relative.</p><CodePanel filename="myrid.toml" language="TOML" code={config} note="Static output · adaptive module preloading" /></div>
      </section>
      <section className="deployment-section"><div className="deployment-number">03</div><div><p className="section-eyebrow"><span>DEPLOYMENT</span> / GITHUB PAGES</p><h2>Push to main.<br /><span>Publish the built site.</span></h2><p>The repository workflow type-checks the showcase, builds it with the Myrid CLI, and publishes the generated <code>dist/</code> directory. Pull requests run checks but do not deploy.</p><p>For the first deployment, open repository <strong>Settings → Pages</strong> and choose <strong>GitHub Actions</strong> as the build and deployment source.</p><a className="text-link" href="https://docs.github.com/en/pages/getting-started-with-github-pages/configuring-a-publishing-source-for-your-github-pages-site" target="_blank" rel="noreferrer">GitHub Pages setup guide <span>↗</span></a></div></section>
      <section className="getting-started-callout"><span className="callout-mark">↗</span><div><h2>Explore the source code.</h2><p>Myrid is under active development. Package APIs and compiler behavior continue to evolve alongside the examples.</p></div><a className="button button-dark" href="https://github.com/Frank1o3/myrid" target="_blank" rel="noreferrer">Open repository <span>↗</span></a></section>
    </div>
  );
}
