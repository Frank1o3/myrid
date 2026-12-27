import "./styles/global.css";
import { onCleanup, signal, type Signal } from "@myrid/runtime";
import { createRouter, Link, RouterView, type RouteLocation, type Router } from "@myrid/router";
import Button from "./components/Button";
import { Card } from "./components/Card";
import { CounterReadout } from "./components/CounterReadout";

let routeCleanupCount = 0;
let lastRouterError = "";

function HomePage(count: Signal<number>) {
  const iconProps = { viewBox: "0 0 16 16", "aria-label": "Myrid mark" };
  const customConfig = { label: "ready" };
  return (
    <Card title="Counter">
      <CounterReadout id="count" label="Count" count={count} />
      <Button
        id="increment"
        label="Increment"
        onClick={() => count.update((value) => value + 1)}
      />
      <svg id="framework-svg" {...iconProps}>
        <circle cx={8} cy={8} r={6} fill="currentColor" />
        <foreignObject width={4} height={4}>
          <div id="svg-html-island">HTML island</div>
        </foreignObject>
      </svg>
      <myrid-test-control id="custom-element" config={customConfig} />
    </Card>
  );
}

function UserPage(route: RouteLocation) {
  const localCount = signal(0);
  onCleanup(() => {
    routeCleanupCount += 1;
  });
  return (
    <section className="user-page">
      <h2>User {route.params.id}</h2>
      <p id="route-query">Tab: {route.query.get("tab")}</p>
      <p id="route-hash">Hash: {route.hash}</p>
      <p id="route-local-count">{localCount.get()}</p>
      <button id="route-increment" onClick={() => localCount.update((value) => value + 1)}>
        Increment route state
      </button>
    </section>
  );
}

function MissingPage(route: RouteLocation) {
  return <p id="route-not-found" role="status">No Myrid route for {route.path}</p>;
}

function BrokenPage(): Node {
  onCleanup(() => {
    routeCleanupCount += 1;
  });
  throw new Error("example route render failed");
}

function ConnectedNodePage(): Node {
  return document.body;
}

export let router: Router;

export function getRouteCleanupCount() {
  return routeCleanupCount;
}

export function getRouterError() {
  return lastRouterError;
}

export function App() {
  const count = signal(0);
  const appRouter = createRouter(
    [
      { path: "/", component: () => HomePage(count) },
      { path: "/users/:id", component: UserPage },
      { path: "/broken", component: BrokenPage },
      { path: "/connected-node", component: ConnectedNodePage },
      { path: "/dashboard", load: () => import("./pages/Dashboard").then((module) => module.Dashboard) },
      { path: "/lazy-failure", load: () => Promise.reject(new Error("lazy route load failed")) },
    ],
    {
      notFound: MissingPage,
      onError(error) {
        lastRouterError = String(error);
      },
    },
  );
  router = appRouter;
  return (
    <main className="page">
      <h1>Hello from Myrid</h1>
      <nav aria-label="Example routes">
        <Link id="route-home-link" router={appRouter} to="/">Home</Link>
        <Link id="route-user-link" router={appRouter} to="/users/42?tab=profile#bio">User 42</Link>
        <Link id="route-dashboard-link" router={appRouter} to="/dashboard">Dashboard</Link>
        <Link id="route-missing-link" router={appRouter} to="/does-not-exist">Unknown route</Link>
      </nav>
      <RouterView id="route-view" router={appRouter} />
    </main>
  );
}
