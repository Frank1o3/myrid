# @myrid/realtime

Browser-native WebSocket and Server-Sent Events connections with reactive connection state,
message subscriptions, bounded reconnect backoff, and optional Myrid owner cleanup.

The package is private and is not published to a registry. In-repository applications use the npm
workspace; standalone projects need a local/vendor dependency until package publication is decided.

```ts
import { createEventStream, createWebSocket } from "@myrid/realtime";

const updates = createEventStream("/api/updates", {
  reconnect: { maxAttempts: 6, minDelayMs: 300, maxDelayMs: 8000 },
});
updates.on("task-updated", ({ data }) => console.log(data));

const socket = createWebSocket("wss://example.test/chat", {
  heartbeat: { intervalMs: 20_000, message: { type: "keepalive" } },
});
socket.send({ type: "join", room: "general" });
```

Both APIs begin connecting when created. Calling them during a component owner registers disposal
with that owner by default. Set `ownerCancellation: false` for deliberately shared connections;
those must be closed or disposed explicitly. `state()` and `message()` are reactive reads. WebSocket
heartbeat messages are application messages because browsers do not expose protocol ping frames.
EventSource remains server-to-client; WebSocket is bidirectional.
