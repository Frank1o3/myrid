// @ts-check

import { signal } from "@myrid/runtime";
import {
  normalizeReconnect,
  reconnectDelay,
  registerOwnerCleanup,
} from "./shared.js";

/** @typedef {import("../types/index.d.ts").EventStreamMessage} EventStreamMessage */

/**
 * Create an owner-aware Server-Sent Events connection. Named listeners are
 * rebound whenever a failed native source is replaced.
 *
 * @param {string | URL} url
 * @param {import("../types/index.d.ts").EventStreamOptions} [options]
 * @returns {import("../types/index.d.ts").EventStreamConnection}
 */
export function createEventStream(url, options = {}) {
  const address = url instanceof URL ? url.href : url;
  const policy = normalizeReconnect(options.reconnect);
  const state = signal(
    /** @type {import("../types/index.d.ts").ConnectionState} */ ({
      status: "closed",
      attempt: 0,
    }),
  );
  const latest = signal(
    /** @type {EventStreamMessage | undefined} */ (undefined),
  );
  /** @type {Set<{type: string, listener: (message: EventStreamMessage, event: MessageEvent) => void}>} */
  const listeners = new Set();
  const factory =
    options.factory ?? ((target, init) => new EventSource(target, init));
  /** @type {EventSource | undefined} */
  let source;
  /** @type {ReturnType<typeof setTimeout> | undefined} */
  let reconnectTimer;
  let attempt = 0;
  let intentionallyClosed = false;
  let disposed = false;

  const clearTimer = () => {
    if (reconnectTimer !== undefined) clearTimeout(reconnectTimer);
    reconnectTimer = undefined;
  };

  /** @param {string} type @param {MessageEvent} event */
  const deliver = (type, event) => {
    const message = Object.freeze({
      type,
      data: event.data,
      id: event.lastEventId,
      origin: event.origin,
      event,
    });
    latest.set(message);
    for (const subscription of [...listeners]) {
      if (subscription.type === type) subscription.listener(message, event);
    }
  };

  /** @param {EventSource} active */
  const bindListeners = (active) => {
    for (const subscription of listeners) {
      if (subscription.type === "message") continue;
      active.addEventListener(
        subscription.type,
        (/** @type {Event} */ event) => {
          if (active === source)
            deliver(subscription.type, /** @type {MessageEvent} */ (event));
        },
      );
    }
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
    clearTimer();
    const previous = source;
    source = undefined;
    previous?.close();
    intentionallyClosed = false;
    state.set({
      status: reconnecting ? "reconnecting" : "connecting",
      attempt,
    });
    try {
      source = factory(address, {
        withCredentials: options.withCredentials ?? false,
      });
    } catch (error) {
      state.set({ status: "error", attempt, error });
      scheduleReconnect(error);
      return;
    }
    const active = source;
    bindListeners(active);
    active.onopen = () => {
      if (active !== source || disposed) return;
      attempt = 0;
      state.set({ status: "open", attempt });
    };
    active.onmessage = (event) => {
      if (active === source && !disposed) deliver("message", event);
    };
    active.onerror = (event) => {
      if (active !== source || disposed) return;
      state.set({ status: "error", attempt, error: event });
      active.close();
      source = undefined;
      if (!intentionallyClosed) scheduleReconnect(event);
    };
  };

  connect();
  const connection = Object.freeze({
    state: () => state.get(),
    message: () => latest.get(),
    /** @param {string} type @param {(message: EventStreamMessage, event: MessageEvent) => void} listener */
    on(type, listener) {
      if (
        typeof type !== "string" ||
        type.length === 0 ||
        typeof listener !== "function"
      ) {
        throw new TypeError(
          "EventStream.on expects a non-empty event type and listener.",
        );
      }
      const subscription = { type, listener };
      listeners.add(subscription);
      if (source !== undefined && type !== "message") {
        const activeSource = source;
        activeSource.addEventListener(type, (event) => {
          if (source === activeSource)
            deliver(type, /** @type {MessageEvent} */ (event));
        });
      }
      let active = true;
      const unsubscribe = () => {
        if (!active) return;
        active = false;
        listeners.delete(subscription);
      };
      registerOwnerCleanup(unsubscribe, options.ownerCancellation !== false);
      return unsubscribe;
    },
    connect() {
      if (disposed) throw new Error("Cannot connect a disposed EventSource.");
      attempt = 0;
      connect();
    },
    close() {
      intentionallyClosed = true;
      clearTimer();
      source?.close();
      source = undefined;
      state.set({ status: "closed", attempt });
    },
    dispose() {
      if (disposed) return;
      disposed = true;
      intentionallyClosed = true;
      clearTimer();
      source?.close();
      source = undefined;
      listeners.clear();
      state.set({ status: "closed", attempt });
    },
  });
  registerOwnerCleanup(
    () => connection.dispose(),
    options.ownerCancellation !== false,
  );
  return connection;
}
