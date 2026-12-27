import { createEventStream, createWebSocket } from "@myrid/realtime";
import type {
  EventStreamConnection,
  WebSocketConnection,
} from "@myrid/realtime";
import { onCleanup, signal } from "@myrid/runtime";
import { Button } from "@myrid/ui";

type Socket = WebSocketConnection<{ type: string }, unknown>;

export function RealtimePage() {
  const socket = signal<Socket | undefined>(undefined);
  const events = signal<EventStreamConnection | undefined>(undefined);
  const latest = signal("No message received");

  const disposeConnections = () => {
    socket.get()?.dispose();
    events.get()?.dispose();
  };
  onCleanup(disposeConnections);

  const connect = () => {
    disposeConnections();
    const protocol = location.protocol === "https:" ? "wss:" : "ws:";
    const nextSocket = createWebSocket<{ type: string }, unknown>(
      `${protocol}//${location.host}/ws/updates`,
    );
    nextSocket.onMessage((message) => latest.set(JSON.stringify(message)));
    const nextEvents = createEventStream("/events/updates");
    nextEvents.on("update", ({ data }) => latest.set(data));
    socket.set(nextSocket);
    events.set(nextEvents);
  };

  return (
    <section aria-labelledby="realtime-title">
      <h2 id="realtime-title">Realtime updates</h2>
      <p id="realtime-status">WebSocket: {socket.get()?.state().status ?? "idle"}</p>
      <p id="events-status">Event stream: {events.get()?.state().status ?? "idle"}</p>
      <p id="realtime-message">{latest.get()}</p>
      <Button id="connect-realtime" onClick={connect}>
        Connect
      </Button>
    </section>
  );
}
