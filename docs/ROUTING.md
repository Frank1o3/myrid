# SPA routing

`@myrid/router` is a first-party browser ESM package. It uses native `URL`, `URLSearchParams`, the
History API, and Myrid runtime ownership. The compiler resolves it as one explicit package
specifier and emits one content-hashed router asset per build graph. It does not enable general
npm package resolution.

## Basic use

Route components receive a `RouteLocation` argument:

```tsx
import { createRouter, Link, RouterView, type RouteLocation } from "@myrid/router";

function Home() {
  return <h2>Home</h2>;
}

function User(route: RouteLocation) {
  return <h2>User {route.params.id}</h2>;
}

const router = createRouter(
  [
    { path: "/", component: Home },
    { path: "/users/:id", component: User },
    { path: "/dashboard", load: () => import("./pages/Dashboard").then((module) => module.Dashboard) },
  ],
  { basePath: "/console" },
);

export function App() {
  return (
    <main>
      <nav aria-label="Main navigation">
        <Link router={router} to="/">Home</Link>
        <Link router={router} to="/users/42">User 42</Link>
      </nav>
      <RouterView router={router} />
    </main>
  );
}
```

`RouterView` returns a persistent host element. It is normally rendered once inside the application
shell. Its optional `id` and `className` are applied to that host. Route components return one DOM
`Node`, following Myrid's current component contract. A returned root node must be detached so the
router can stage it before changing history or the active view.

## Matching rules

- Top-level definitions use absolute root-relative paths. Child paths are relative to their parent;
  an empty child path matches the parent path. A segment beginning with `:` is a named parameter,
  such as `/users/:id`; names must be unique within one path.
- Matching is case-sensitive and requires the same number of path segments. Optional and wildcard
  patterns are not supported.
- A route with more literal segments wins over a less-specific dynamic route. For example,
  `/users/new` wins over `/users/:id`.
- Two equal-precedence patterns that can match the same path are rejected when the router is
  created. Repeated parameter names, empty definition segments, malformed percent escapes, and
  encoded slash or backslash separators are rejected.
- A trailing slash is removed for route matching and for `navigate()` targets, except that `/`
  remains `/`. `RouteLocation.path` is relative to `basePath` and uses this normalized form.
- `basePath` is an optional static pathname prefix. Route definitions stay relative to that
  prefix: with `basePath: "/console"`, route `/users/:id` matches `/console/users/42`.
  `router.href("/users/42")` resolves to `/console/users/42`. The router base path controls route
  matching and navigation. Generated asset URLs follow `[build].base` (default `/`) independently.
- Unknown paths produce a location with `status: "not-found"`. The optional `notFound` component
  receives that location. Without one, the outlet renders an accessible status paragraph.

`RouteLocation` exposes `status`, normalized `path`, decoded `params`, a `URLSearchParams` query,
the hash including `#`, the absolute `url`, and the matched `pattern` when one exists. Query and
hash do not affect route matching. When route data loaders are configured, `data` contains an
immutable map from each matched route pattern to that route's resolved value.

## Nested layouts, guards, and route data

Routes can declare relative children and a layout. A layout wraps that route and its descendants;
its `children` prop is lazy Myrid child content, so nested route components are created under the
layout's owner when the layout inserts them:

```ts
const router = createRouter([
  {
    path: "/teams",
    layout: TeamLayout,
    loadData: (location, signal) => loadTeamShell(location, signal),
    children: [
      {
        path: ":teamId",
        beforeEnter: (location, signal) => canViewTeam(location.params.teamId, signal),
        loadData: (location, signal) => loadTeam(location.params.teamId, signal),
        load: () => import("./TeamPage").then((module) => module.TeamPage),
      },
    ],
  },
]);
```

Parent guards and data loaders run for matched descendants. Data is exposed by normalized route
pattern, for example `location.data?.["/teams"]` and `location.data?.["/teams/:teamId"]`. A guard
can return `false` to cancel navigation. Guards and loaders receive an `AbortSignal`; a later
navigation aborts their work and prevents obsolete results from committing. `router.navigationPending()`
reads the pending state and `router.onNavigation(listener)` observes transitions.

## Navigation and links

`router.current()` returns the current route snapshot. `router.href(to)` resolves a target to an
absolute URL. `router.navigate(to, { replace })` uses `history.pushState()` by default and
`history.replaceState()` when `replace` is true. It returns `false` for an external or out-of-base
target, invalid URL, history failure, or route render failure. Navigating to an unknown in-base
path succeeds and displays the not-found route.

`Link` emits an ordinary anchor with a real `href`. A `RouterView` delegates same-origin clicks to
the router when the URL is inside its base path. It leaves browser behavior intact for modified
clicks, non-primary buttons, `download`, any explicit `target`, `rel="external"`, external
origins, and links outside the base path. Set `replace` on `Link` to replace the current history
entry.

The router listens for `popstate` while at least one `RouterView` is mounted. Back and forward
navigation render the corresponding route without reloading the document. When the final outlet is
disposed, its shared delegated listeners are removed; mounting an outlet again synchronizes the
router with the current browser URL.

## Route ownership and errors

The application root and shell keep their existing owners across navigation. For each candidate
route, `RouterView` creates a fresh detached owner and invokes the route component inside it. Only
after route setup succeeds does the router update browser history, replace the outlet subtree, and
dispose the previous route owner. Route-local signals, effects, `onCleanup` callbacks, and
owner-scoped listeners therefore end with that route. State owned by the application shell remains
available across route changes.

Lazy route loaders return a component and are called only when their route is requested. The
previous route stays visible while loading. The compiler derives CSS dependencies for literal lazy
imports, starts loading those stylesheets alongside the module, and resolves the route loader only
after both finish. Stylesheet requests are deduplicated; a failed stylesheet request can be retried
on a later navigation. Navigation commits its URL only after the module and its styles load and the
route has rendered into a detached owner. Newer navigation invalidates older pending loads. Native
ESM caching is retained. If a route loader fails, current route and URL stay unchanged for
programmatic navigation.

If route setup throws or returns a non-`Node`, the candidate owner is disposed immediately, the
existing DOM and current route remain active, and `onError(error, location)` is called. A failed
programmatic navigation does not add a history entry. If a `popstate` destination fails, the old
view stays mounted and the URL is restored with `replaceState`. Errors thrown by the error handler
are caught and sent to `console.error`.

`onError` reports route render, route data, and loader failures. Client guards only control
navigation experience and are not an authorization boundary. Route module loaders may use native
dynamic imports. The router deduplicates an in-flight load for the same route module; a rejected
load can be retried on a later navigation. Multiple mounted `RouterView`s share router listeners.
Disposal unregisters that view and prevents its pending navigation from committing into its host.

## Limits

This package does not implement server-side rendering or file-based routes. The server remains
responsible for authorization and trusted business rules.
