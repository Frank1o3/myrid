type PageIntroProps = { eyebrow: string; title: string; description: string };
type FeatureCardProps = { number: string; label: string; title: string; description: string; tone: "violet" | "mint" | "orange" };
type PackageCardProps = { name: string; category: string; description: string; detail: string; mark: string; featured?: boolean };
type CodePanelProps = { filename: string; language: string; code: string; note: string };

export function BrandMark() {
  return <span className="brand-mark" aria-hidden="true"><span /><span /><span /></span>;
}

export function SiteHeader() {
  return (
    <header className="site-header">
      <a className="brand" href="#/home" aria-label="Myrid home"><BrandMark /><span>myrid</span></a>
      <nav className="main-nav" aria-label="Main navigation">
        <a href="#/architecture">Architecture</a>
        <a href="#/packages">Packages</a>
        <a href="#/getting-started">Get started</a>
      </nav>
      <a className="header-link" href="https://github.com/Frank1o3/myrid" target="_blank" rel="noreferrer">GitHub <span>↗</span></a>
    </header>
  );
}

export function SiteFooter() {
  return (
    <footer className="site-footer">
      <div className="footer-brand-wrap">
        <a className="brand footer-brand" href="#/home"><BrandMark /><span>myrid</span></a>
        <p>Modular Yet Reactive Interface Development.</p>
      </div>
      <div className="footer-links">
        <a href="#/architecture">Architecture</a><a href="#/packages">Packages</a>
        <a href="#/getting-started">Get started</a>
        <a href="https://github.com/Frank1o3/myrid" target="_blank" rel="noreferrer">Source ↗</a>
      </div>
      <div className="footer-meta"><span>BUILT FOR THE OPEN WEB</span><a href="#/home">BACK TO TOP ↑</a></div>
    </footer>
  );
}

export function PageIntro(props: PageIntroProps) {
  return (
    <section className="page-intro">
      <p className="section-eyebrow"><span>{props.eyebrow}</span></p>
      <h1>{props.title}</h1>
      <p className="page-intro-description">{props.description}</p>
    </section>
  );
}

export function FeatureCard(props: FeatureCardProps) {
  return (
    <article className={"feature-card feature-card-" + props.tone}>
      <div className="feature-card-top"><span>{props.number} / {props.label}</span><span className="feature-symbol">{props.number}</span></div>
      <h3>{props.title}</h3>
      <p>{props.description}</p>
    </article>
  );
}

export function PackageCard(props: PackageCardProps) {
  return (
    <article className={props.featured ? "package-card package-card-featured" : "package-card"}>
      <div className="package-card-top"><span className="package-mark">{props.mark}</span><span className="package-category">{props.category}</span></div>
      <h2>{props.name}</h2>
      <p>{props.description}</p>
      <div className="package-card-detail">{props.detail}</div>
      {props.featured ? <span className="package-featured-label">FOUNDATION PACKAGE</span> : null}
    </article>
  );
}

export function CodePanel(props: CodePanelProps) {
  return (
    <div className="code-panel">
      <div className="code-panel-header">
        <span className="code-file"><i />{props.filename}</span><span className="code-language">{props.language}</span>
      </div>
      <pre><code>{props.code}</code></pre>
      <div className="code-panel-footer"><span><i />{props.note}</span><span>MYRID</span></div>
    </div>
  );
}
