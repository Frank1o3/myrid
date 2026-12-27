/** State of a native realtime connection. */
export interface ConnectionState {
  readonly status:
    "connecting" | "open" | "closing" | "closed" | "reconnecting" | "error";
  readonly attempt: number;
  readonly error?: unknown;
  readonly code?: number;
  readonly reason?: string;
}

/** Bounded exponential reconnect policy. */
export interface ReconnectOptions {
  readonly maxAttempts?: number;
  readonly minDelayMs?: number;
  readonly maxDelayMs?: number;
  readonly factor?: number;
}

/** Browser data accepted by WebSocket.send. */
export type WebSocketSendData = string | ArrayBuffer | ArrayBufferView | Blob;

/** Options for a first-party browser WebSocket connection. */
export interface WebSocketOptions<TSend = unknown, TReceive = unknown> {
  readonly protocols?: string | string[];
  readonly reconnect?: ReconnectOptions | false;
  /** Application message sent periodically; browsers do not expose WebSocket ping frames. */
  readonly heartbeat?: { readonly intervalMs: number; readonly message: TSend };
  readonly serialize?: (message: TSend) => WebSocketSendData;
  readonly deserialize?: (event: MessageEvent) => TReceive;
  readonly ownerCancellation?: boolean;
  /** Primarily useful for deterministic tests or a compatible WebSocket implementation. */
  readonly factory?: (url: string, protocols?: string | string[]) => WebSocket;
}

/** A bidirectional native WebSocket with reactive connection and latest-message state. */
export interface WebSocketConnection<TSend = unknown, TReceive = unknown> {
  state(): ConnectionState;
  message(): TReceive | undefined;
  connect(): void;
  send(message: TSend): boolean;
  onMessage(
    listener: (message: TReceive, event: MessageEvent) => void,
  ): () => void;
  close(code?: number, reason?: string): void;
  dispose(): void;
}

/** Create and connect a native browser WebSocket. */
export declare function createWebSocket<TSend = unknown, TReceive = unknown>(
  url: string | URL,
  options?: WebSocketOptions<TSend, TReceive>,
): WebSocketConnection<TSend, TReceive>;

/** A server-sent event payload, including its native event. */
export interface EventStreamMessage {
  readonly type: string;
  readonly data: string;
  readonly id: string;
  readonly origin: string;
  readonly event: MessageEvent;
}

/** Options for one native EventSource connection. */
export interface EventStreamOptions {
  readonly withCredentials?: boolean;
  readonly reconnect?: ReconnectOptions | false;
  readonly ownerCancellation?: boolean;
  /** Primarily useful for deterministic tests or a compatible EventSource implementation. */
  readonly factory?: (url: string, init?: EventSourceInit) => EventSource;
}

/** A server-to-client EventSource with named event subscriptions. */
export interface EventStreamConnection {
  state(): ConnectionState;
  message(): EventStreamMessage | undefined;
  on(
    type: string,
    listener: (message: EventStreamMessage, event: MessageEvent) => void,
  ): () => void;
  connect(): void;
  close(): void;
  dispose(): void;
}

/** Create and connect a native Server-Sent Events stream. */
export declare function createEventStream(
  url: string | URL,
  options?: EventStreamOptions,
): EventStreamConnection;
