# @myrid/runtime

Myrid's browser runtime provides fine-grained signals, owner-scoped lifecycle, targeted DOM updates,
and async resource state. It is native ESM and has no runtime dependencies.

The package is private and is not published to a registry. In-repository applications use the npm
workspace; standalone projects need a local/vendor dependency until package publication is decided.

## Reactivity

```ts
import { batch, computed, effect, signal, untrack } from "@myrid/runtime";

const count = signal(0);
const doubled = computed(() => count.get() * 2);
const stop = effect(() => console.log(doubled.get()));

batch(() => {
  count.set(1);
  count.update((value) => value + 1);
});
const snapshot = untrack(() => count.get());
stop();
```

Signals use `get`, `set`, and `update`. Computed values are lazy and equality-aware. Effects run
immediately once and track dependencies on every run. Subsequent runs can use `sync`, `microtask`,
`layout`, or `post` scheduling. `onCleanup` runs before an effect reruns and when its owner is
released.

## Components and ownership

Components are synchronous functions returning DOM nodes. TSX is lowered by the Rust compiler;
applications should not call React or a virtual DOM renderer.

```tsx
import { mount, signal } from "@myrid/runtime";

function Counter() {
  const count = signal(0);
  return (
    <button onClick={() => count.update((value) => value + 1)}>
      Count: {count.get()}
    </button>
  );
}

const app = mount(Counter, document.querySelector("#app"));
// Later, release listeners, effects, and generated DOM:
app.dispose();
```

Use `createOwner` for non-component scopes, `createContext` / `withContext` / `useContext` for
scoped dependency sharing, and `onMount` for work that must happen after synchronous setup. Owners
release children in reverse creation order and abort their owned listeners before cleanups.

`Fragment`, `keyed`, and `Portal` provide direct multi-node, keyed-list, and out-of-tree DOM
operations. `setProp(element, "ref", refObject)` assigns `refObject.current` and clears it on
owner disposal. `ErrorBoundary` catches subtree setup/effect errors and supports fallback reset.

## Async regions

`resource(source, fetcher, options)` starts promise-based work without making the surrounding
component async. Read `state()` for `pending`, `success`, `error`, or `cancelled`; use `data()` for
available data, including retained stale data when `keepPreviousData` is enabled. Resources support
reactive keys, cancellation, timeout, retry, and stale-result protection.

`ResourceBoundary` connects one resource to one DOM region. Its pending and failure UI can be
replaced independently, while successful stale data stays rendered during a refresh:

```tsx
<ResourceBoundary
  resource={user}
  pending={<Skeleton />}
  render={(profile, state) => (
    <Profile profile={profile} refreshing={state.refreshing} />
  )}
  error={(failure, retry) => <ErrorState onRetry={retry} />}
/>
```

```ts
const userId = signal("42");
const user = resource(
  () => userId.get(),
  (id, { signal }) =>
    fetch(`/api/users/${id}`, { signal }).then((response) => response.json()),
  { keepPreviousData: true, timeoutMs: 8_000, retries: 1 },
);
```

Resources publish state rather than suspending the whole tree. `ResourceBoundary` provides the
local fallback behavior; there is no global suspense barrier or automatic transition system.

See the [frontend completeness matrix](../../docs/FRAMEWORK_COMPLETENESS.md) for tested behavior and
known limits. Compiler-lowered intrinsic spreads, HTML/SVG namespace switches including
`foreignObject`, custom-element properties, and DOM refs are supported. Component roots that choose
their namespace dynamically and general spread-child syntax remain outside the current TSX contract.
