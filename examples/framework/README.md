# Framework integration example

This compiled application keeps six focused fixtures in one navigable project so the compiler
resolves all five first-party packages in a single graph:

- `/` exercises synchronous signals and button events.
- `/progressive` renders two independently pending resources.
- `/workspace/teams/core` exercises a nested layout, lazy child slot, and route data.
- `/http-form` submits an accessible form through `@myrid/client`.
- `/realtime` owns WebSocket and EventSource connections and disposes them with its route.
- `/accessible-ui` exercises radio controls and a focus-managed alert dialog.

Run `npm run typecheck:framework` from the repository root, then build with
`cargo run -p myrid-cli -- build examples/framework`. The HTTP and realtime endpoints are example
placeholders and require an application server to provide `/api/profile`, `/ws/updates`, and
`/events/updates` before those actions can connect.
