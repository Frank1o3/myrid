// @ts-check

import { signal } from "@myrid/runtime";
import {
  decodeMessage,
  encodeMessage,
  normalizeReconnect,
  reconnectDelay,
  registerOwnerCleanup,
} from "./shared.js";

/**
 * Create an owner-aware WebSocket connection with reactive status and bounded reconnects.
 * Browser WebSocket has no control-frame ping API; heartbeat sends an application message.
 *
 * @template TSend, TReceive
 * @param {string | URL} url
 * @param {import("../types/index.d.ts").WebSocketOptions<TSend, TReceive>} [options]
 * @returns {import("../types/index.d.ts").WebSocketConnection<TSend, TReceive>}
 */
export function createWebSocket(url, options = {}) {
  const address = url instanceof URL ? url.href : url;
  const policy = normalizeReconnect(options.reconnect);
  if (
    options.heartbeat !== undefined &&
    (!Number.isFinite(options.heartbeat.intervalMs) ||
      options.heartbeat.intervalMs <= 0)
  ) {
    throw new RangeError("Heartbeat intervalMs must be positive.");
  }
  const state = signal(
    /** @type {import("../types/index.d.ts").ConnectionState} */ ({
      status: "closed",
      attempt: 0,
    }),
  );
  const latest = signal(/** @type {TReceive | undefined} */ (undefined));
  const listeners = new Set();
  const factory =
    options.factory ??
    ((target, protocols) => new WebSocket(target, protocols));
  /** @type {WebSocket | undefined} */
  let socket;
  /** @type {ReturnType<typeof setTimeout> | undefined} */
  let reconnectTimer;
  /** @type {ReturnType<typeof setInterval> | undefined} */
  let heartbeatTimer;
  let attempt = 0;
  let intentionallyClosed = false;
  let disposed = false;

  const clearTimers = () => {
    if (reconnectTimer !== undefined) clearTimeout(reconnectTimer);
    if (heartbeatTimer !== undefined) clearInterval(heartbeatTimer);
    reconnectTimer = undefined;
    heartbeatTimer = undefined;
  };

  /** @param {unknown} [error] */
  const scheduleReconnect = (error) => {
    const delay = reconnectDelay(policy, attempt + 1);
    if (disposed || intentionallyClosed || delay === undefined) {
      state.set({
        status: "closed",
        attempt,
        ...(error === undefined ? {} : { error }),
      });
      return;
    }
    attempt += 1;
    state.set({
      status: "reconnecting",
      attempt,
      ...(error === undefined ? {} : { error }),
    });
    reconnectTimer = setTimeout(() => {
      reconnectTimer = undefined;
      connect(true);
    }, delay);
  };

  const connect = (reconnecting = false) => {
    if (disposed) return;
    intentionallyClosed = false;
    clearTimers();
    state.set({
      status: reconnecting ? "reconnecting" : "connecting",
      attempt,
    });
    try {
      socket = factory(address, options.protocols);
    } catch (error) {
      state.set({ status: "error", attempt, error });
      scheduleReconnect(error);
      return;
    }
    const current = socket;
    current.onopen = () => {
      if (disposed || current !== socket) return;
      attempt = 0;
      state.set({ status: "open", attempt });
      const heartbeat = options.heartbeat;
      if (heartbeat !== undefined) {
        heartbeatTimer = setInterval(() => {
          if (current.readyState !== 1) return;
          try {
            const serialized =
              options.serialize?.(heartbeat.message) ??
              encodeMessage(heartbeat.message);
            current.send(
              ArrayBuffer.isView(serialized)
                ? new Uint8Array(
                    serialized.buffer,
                    serialized.byteOffset,
                    serialized.byteLength,
                  ).slice().buffer
                : serialized,
            );
          } catch (error) {
            if (heartbeatTimer !== undefined) clearInterval(heartbeatTimer);
            heartbeatTimer = undefined;
            state.set({ status: "error", attempt, error });
          }
        }, heartbeat.intervalMs);
      }
    };
    current.onmessage = (event) => {
      if (disposed || current !== socket) return;
      try {
        const message = /** @type {TReceive} */ (
          options.deserialize === undefined
            ? decodeMessage(event)
            : options.deserialize(event)
        );
        latest.set(message);
        for (const listener of [...listeners]) listener(message, event);
      } catch (error) {
        state.set({ status: "error", attempt, error });
      }
    };
    current.onerror = (event) => {
      if (!disposed && current === socket)
        state.set({ status: "error", attempt, error: event });
    };
    current.onclose = (event) => {
      if (current !== socket) return;
      socket = undefined;
      if (heartbeatTimer !== undefined) clearInterval(heartbeatTimer);
      heartbeatTimer = undefined;
      if (disposed) return;
      if (intentionallyClosed) {
        state.set({
          status: "closed",
          attempt,
          code: event.code,
          reason: event.reason,
        });
      } else {
        scheduleReconnect({ code: event.code, reason: event.reason });
      }
    };
  };

  connect();

  const connection = Object.freeze({
    state: () => state.get(),
    message: () => latest.get(),
    connect() {
      if (disposed) throw new Error("Cannot connect a disposed WebSocket.");
      if (socket !== undefined) return;
      attempt = 0;
      connect();
    },
    /** @param {TSend} message */
    send(message) {
      if (socket === undefined || socket.readyState !== 1) return false;
      const serialized = options.serialize?.(message) ?? encodeMessage(message);
      socket.send(
        ArrayBuffer.isView(serialized)
          ? new Uint8Array(
              serialized.buffer,
              serialized.byteOffset,
              serialized.byteLength,
            ).slice().buffer
          : serialized,
      );
      return true;
    },
    /** @param {(message: TReceive, event: MessageEvent) => void} listener */
    onMessage(listener) {
      if (typeof listener !== "function")
        throw new TypeError("WebSocket message listener must be a function.");
      listeners.add(listener);
      let active = true;
      const unsubscribe = () => {
        if (!active) return;
        active = false;
        listeners.delete(listener);
      };
      registerOwnerCleanup(unsubscribe, options.ownerCancellation !== false);
      return unsubscribe;
    },
    /** @param {number} [code] @param {string} [reason] */
    close(code, reason) {
      intentionallyClosed = true;
      clearTimers();
      if (socket === undefined) {
        state.set({ status: "closed", attempt });
        return;
      }
      state.set({ status: "closing", attempt });
      socket.close(code, reason);
    },
    dispose() {
      if (disposed) return;
      disposed = true;
      intentionallyClosed = true;
      clearTimers();
      listeners.clear();
      const active = socket;
      socket = undefined;
      active?.close(1000, "Myrid owner disposed");
      state.set({ status: "closed", attempt });
    },
  });
  registerOwnerCleanup(
    () => connection.dispose(),
    options.ownerCancellation !== false,
  );
  return connection;
}
