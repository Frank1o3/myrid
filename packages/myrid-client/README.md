# @myrid/client

A typed browser HTTP client built on native `fetch`, `URL`, `Headers`, and `AbortController`.
Requests return promises; use runtime `resource` when a request should drive reactive UI state.

The package is private and is not published to a registry. In-repository applications use the npm
workspace; standalone projects need a local/vendor dependency until package publication is decided.

```ts
import { createClient } from "@myrid/client";

const api = createClient({
  baseURL: "/api",
  headers: { "x-client": "myrid" },
  credentials: "same-origin",
  defaults: { timeoutMs: 10_000 },
});

const profile = await api.get<{ name: string }>("/profile", {
  query: { include: ["teams", "settings"] },
});
await api.post("/profile", { name: "Ada" });
```

The client has `request`, `get`, `post`, `put`, `patch`, and `delete`. It supports repeated scalar
query values, bracketed nested query keys, JSON bodies, native `FormData` uploads, JSON/text/binary
responses, empty responses, per-request `signal`, and `timeoutMs`. Error classes distinguish HTTP,
network, parse, timeout, and abort failures.

When created inside a Myrid owner, the client captures that owner's cancellation signal by default.
Set `ownerCancellation: false` for a deliberately shared client and pass explicit request signals
when needed. Generic response types are compile-time expectations; they do not validate untrusted
server data at runtime.

Middleware, streaming download progress, query caching, and automatic retry/authentication policy
are not part of this package. See the [frontend completeness matrix](../../docs/FRAMEWORK_COMPLETENESS.md)
for tested scope and limits.
