# Frontend framework completeness

Statuses come from source inspection. They do not record that any command passed.
"Complete" covers only the listed contract. The frontend framework is not yet complete.

| Feature                                      | Status           | Test coverage present                    | Remaining work                                |
| -------------------------------------------- | ---------------- | ---------------------------------------- | --------------------------------------------- |
| Signals, computed, batch, untrack            | Complete         | Runtime unit tests                       | Stress and cycle tests                        |
| Effects, scheduling, cleanup                 | Partial          | Unit and browser tests                   | Async rejection routing                       |
| Ownership, context, disposal                 | Partial          | Unit and browser tests                   | Fragment roots in context and error fallbacks |
| Fragments and multiple roots                 | Undertested      | Compiler, unit and manual browser checks | Verify fragment disposal in all containers    |
| Keyed lists                                  | Partial          | Browser smoke                            | More reorder edge cases                       |
| Refs, DOM properties, forms, custom elements | Partial          | Browser smoke                            | Broader property coverage                     |
| SVG namespaces                               | Compiler-blocked | Static SVG only                          | JSX inside expressions and component roots    |
| Portals                                      | Undertested      | No dedicated test found                  | Target and disposal tests                     |
| Error boundaries                             | Partial          | Browser smoke                            | Cleanup failure cases                         |
| Async resources and local boundaries         | Partial          | Unit and browser tests                   | Shared ownership                              |
| Transitions                                  | Missing          | None                                     | Enter and exit primitives with reduced motion |
| Nested routes, layouts, guards, data         | Partial          | Unit and browser tests                   | Reuse ancestor layouts                        |
| Lazy routes and cancellation                 | Partial          | Browser smoke                            | Not used by the six-page example              |
| Route errors, pending UI, initial failure    | Partial          | onError and pending listener             | Route-level fallback                          |
| HTTP client                                  | Partial          | Client unit tests                        | Date query values, middleware, progress       |
| WebSocket and SSE                            | Partial          | Fake transports                          | Real server tests, SSE resume                 |
| UI components                                | Partial          | Browser smoke for some                   | Toast stack, combobox, unique tab IDs         |
| UI accessibility                             | Partial          | Limited browser checks                   | Menu keys, Escape, focus ring, screen readers |
| Form field labelling                         | Undertested      | Manual browser check                     | Add to automated smoke test                   |
| First-party package graph                    | Undertested      | Integration tests not reviewed           | Confirm locally                               |
| JSX text whitespace                          | Partial          | None found                               | Standard JSX trimming                         |
| Package declarations                         | Partial          | Package and example typechecks           | Public API type tests                         |
| Six-page integration app                     | Undertested      | Browser smoke                            | Local run, backend for HTTP and realtime      |
| `myrid init` vendored runtime                | Partial          | Checks that files exist                  | Vendor every runtime module                   |
