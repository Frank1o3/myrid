import { listen, signal } from "@myrid/runtime";
import { SiteFooter, SiteHeader } from "./components/SiteChrome";
import { ArchitecturePage } from "./pages/ArchitecturePage";
import { GettingStartedPage } from "./pages/GettingStartedPage";
import { HomePage } from "./pages/HomePage";
import { PackagesPage } from "./pages/PackagesPage";

type PageId = "home" | "architecture" | "packages" | "getting-started";

function readPage(): PageId {
  const route = window.location.hash.slice(1).replace(/^\/+/, "").split(/[/?#]/, 1)[0];
  switch (route) {
    case "architecture":
    case "packages":
    case "getting-started":
      return route;
    default:
      return "home";
  }
}

export function App() {
  const currentPage = signal<PageId>(readPage());
  listen(window, "hashchange", () => currentPage.set(readPage()));

  return (
    <div className="site-shell">
      <SiteHeader />
      <main id="main-content" className="main-content">
        {currentPage.get() === "architecture" ? <ArchitecturePage /> :
          currentPage.get() === "packages" ? <PackagesPage /> :
            currentPage.get() === "getting-started" ? <GettingStartedPage /> :
              <HomePage />}
      </main>
      <SiteFooter />
    </div>
  );
}
