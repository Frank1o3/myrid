import { createRouter } from "@myrid/router";
import type { RouteLocation } from "@myrid/router";
import { signal } from "@myrid/runtime";
import { Home } from "./pages/Home";
import { Start, Faq } from "./pages/Docs";
import { Roadmap } from "./pages/Roadmap";

export const path = signal("/");
function page(title: string, render: () => Node) {
  return (location: RouteLocation) => {
    path.set(location.path);
    document.title = `${title} · Myrid`;
    queueMicrotask(() => window.scrollTo(0, 0));
    return render();
  };
}

export const router = createRouter(
  [
    { path: "/", component: page("Home", () => <Home />) },
    { path: "/start", component: page("Get started", () => <Start />) },
    { path: "/roadmap", component: page("Roadmap", () => <Roadmap />) },
    { path: "/faq", component: page("FAQ", () => <Faq />) },
  ],
  {
    basePath: "/myrid",
    notFound: page("Not found", () => (
      <div>
        <h1>Page not found</h1>
        <p><a href="/myrid/">Back to the home page</a></p>
      </div>
    )),
  },
);
