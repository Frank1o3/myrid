# @myrid/router

A native History API router for Myrid browser applications. Route components receive a
`RouteLocation`; `RouterView` owns and replaces only the active route subtree.

The package is private and is not published to a registry. In-repository applications use the npm
workspace; standalone projects need a local/vendor dependency until package publication is decided.

```tsx
import { createRouter, Link, RouterView } from "@myrid/router";

function Home() {
  return <h2>Home</h2>;
}

function User(route) {
  return <h2>User {route.params.id}</h2>;
}

function TeamLayout(props) {
  return <section><header>Teams</header>{props.children}</section>;
}

const router = createRouter([
  { path: "/", component: Home },
  { path: "/users/:id", component: User },
  {
    path: "/teams",
    layout: TeamLayout,
    loadData: async () => fetch("/api/team-shell").then((response) => response.json()),
    children: [
      {
        path: ":id",
        beforeEnter: (route, signal) => canViewTeam(route.params.id, signal),
        loadData: (route, signal) => loadTeam(route.params.id, signal),
        load: () => import("./TeamPage").then((module) => module.TeamPage),
      },
    ],
  },
  {
    path: "/reports",
    load: () => import("./reports").then((module) => module.Reports),
  },
]);

export function App() {
  return (
    <main>
      <nav aria-label="Main">
        <Link router={router} to="/">
          Home
        </Link>
      </nav>
      <RouterView router={router} />
    </main>
  );
}
```

`router.navigate(path, { replace })` navigates programmatically and `router.current()` returns the
current route snapshot. Nested route layouts receive lazy `children`; route guards and data loaders
receive an `AbortSignal`. A navigation stays pending while guards, data, lazy modules, and their
styles resolve, while the current route remains visible. Newer navigation aborts obsolete guards and
data work and prevents stale commits. `navigationPending()` and `onNavigation()` expose pending
state without creating another reactive store.

Routes support static and `:parameter` path segments, nested layouts, query parameters, hash
fragments, base paths, links, and browser back/forward navigation. Route `loadData` results are
available on `RouteLocation.data`, keyed by the route pattern that loaded them. Client guards are
for navigation experience only; authorization and trusted decisions stay on the server.

See [routing semantics and examples](../../docs/ROUTING.md) and the
[frontend completeness matrix](../../docs/FRAMEWORK_COMPLETENESS.md).
