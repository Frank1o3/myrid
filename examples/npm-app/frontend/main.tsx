import { nanoid } from "nanoid";
import { createRouter, Link, RouterView } from "@myrid/router";
import { signal } from "@myrid/runtime";
import type { RouteLocation } from "@myrid/router";

function HomePage() {
  const visitCount = signal(0);
  const sessionId = nanoid(8);

  return (
    <section>
      <h2>Home</h2>
      <p id="session-id">Session ID: {sessionId}</p>
      <p id="visit-count">Visits: {visitCount.get()}</p>
      <button id="visit-button" onClick={() => visitCount.update((count) => count + 1)}>
        Count a visit
      </button>
      <p>
        <Link id="feature-link" router={router} to="/feature/example">Open the lazy feature</Link>
      </p>
    </section>
  );
}

function NotFoundPage(location: RouteLocation) {
  return <p role="status">No route for {location.path}</p>;
}

const router = createRouter(
  [
    { path: "/", component: HomePage },
    {
      path: "/feature/:id",
      load: () => import("./routes/feature").then(({ FeaturePage }) => FeaturePage),
    },
  ],
  { notFound: NotFoundPage },
);

export function App() {
  return (
    <main>
      <h1>Myrid with installed npm dependencies</h1>
      <nav aria-label="Application routes">
        <Link router={router} to="/">Home</Link>
      </nav>
      <RouterView id="route-view" router={router} />
    </main>
  );
}
