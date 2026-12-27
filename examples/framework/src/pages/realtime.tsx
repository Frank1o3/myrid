import { createEventStream, createWebSocket } from "@myrid/realtime";
import type { WebSocketConnection } from "@myrid/realtime";
import { onCleanup, signal } from "@myrid/runtime";
import { Button } from "@myrid/ui";

export function RealtimePage() {
  const status = signal("Not connected");
  const latest = signal("No message received");
  let socket: WebSocketConnection<{ type: string }, unknown> | undefined;
  let events: ReturnType<typeof createEventStream> | undefined;
  onCleanup(() => {
    socket?.dispose();
    events?.dispose();
  });
  return (
    <section aria-labelledby="realtime-title">
      <h2 id="realtime-title">Realtime updates</h2>
      <p id="realtime-status">{status.get()}</p>
      <p id="realtime-message">{latest.get()}</p>
      <Button
        id="connect-realtime"
        onClick={() => {
          status.set("Connecting");
          socket = createWebSocket(`ws://${location.host}/ws/updates`);
          socket.onMessage((message) => latest.set(JSON.stringify(message)));
          events = createEventStream("/events/updates");
          events.on("update", ({ data }) => latest.set(data));
        }}
      >
        Connect
      </Button>
    </section>
  );
}
