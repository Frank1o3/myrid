import { effect, listen, signal } from "@myrid/runtime";

type ThemeMode = "dark" | "light";

function ThemeToggle() {
  const preference = window.matchMedia("(prefers-color-scheme: dark)");
  const systemIsDark = signal(preference.matches);
  const override = signal<ThemeMode | null>(null);

  listen(preference, "change", () => systemIsDark.set(preference.matches));

  effect(() => {
    const selected = override.get();
    if (selected === null) {
      document.documentElement.removeAttribute("data-theme");
    } else {
      document.documentElement.setAttribute("data-theme", selected);
    }
  });

  const activeMode = () =>
    override.get() ?? (systemIsDark.get() ? "dark" : "light");

  return (
    <button
      className="theme-toggle"
      type="button"
      aria-label="Toggle color theme"
      onClick={() => override.set(activeMode() === "dark" ? "light" : "dark")}
    >
      <span aria-hidden="true">{activeMode() === "dark" ? "☼" : "☾"}</span>
      <span className="theme-toggle-label">{activeMode() === "dark" ? "Light" : "Dark"}</span>
    </button>
  );
}

export function SiteHeader() {
  return (
    <header className="site-header">
      <a className="brand" href="#top" aria-label="Myrid home">
        <span className="brand-mark" aria-hidden="true">m</span>
        <span className="brand-word">myrid<span className="brand-dot">.</span></span>
      </a>
      <nav className="site-nav" aria-label="Main navigation">
        <a href="#why">Why Myrid</a>
        <a href="#architecture">Architecture</a>
        <a href="#packages">Packages</a>
        <a href="#status">Project status</a>
      </nav>
      <div className="header-actions">
        <a className="source-link" href="https://github.com/Frank1o3/myrid">Source <span aria-hidden="true">↗</span></a>
        <ThemeToggle />
      </div>
    </header>
  );
}

export function SiteFooter() {
  return (
    <footer className="site-footer">
      <div className="footer-main">
        <a className="brand" href="#top">
          <span className="brand-mark" aria-hidden="true">m</span>
          <span className="brand-word">myrid<span className="brand-dot">.</span></span>
        </a>
        <p>Modular Yet Reactive Interface Development.</p>
        <a className="footer-github" href="https://github.com/Frank1o3/myrid">Explore the repository <span aria-hidden="true">↗</span></a>
      </div>

      <aside className="ai-disclosure" aria-labelledby="ai-disclosure-title">
        <span className="disclosure-mark" aria-hidden="true">AI</span>
        <div>
          <h2 id="ai-disclosure-title">AI-assisted development disclosure</h2>
          <p>
            Myrid and this website are developed with substantial AI assistance across
            implementation, debugging, research, and documentation. The project maintainer
            sets the direction and reviews changes. AI-generated work is checked against
            the architecture, documented behavior, and available tests; it is not assumed
            to be correct.
          </p>
        </div>
      </aside>

      <div className="footer-bottom">
        <span>Experimental software. Pre-alpha.</span>
        <a href="#top">Back to top ↑</a>
      </div>
    </footer>
  );
}
