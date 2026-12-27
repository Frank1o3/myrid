import assert from "node:assert/strict";
import test from "node:test";

import { createOwner } from "../../myrid-runtime/src/index.js";
import { createEventStream, createWebSocket } from "../src/index.js";

class FakeWebSocket {
  static instances = [];
  readyState = 0;
  onopen = null;
  onmessage = null;
  onerror = null;
  onclose = null;
  sent = [];
  closed = [];
  constructor(url, protocols) {
    this.url = url;
    this.protocols = protocols;
    FakeWebSocket.instances.push(this);
  }
  open() {
    this.readyState = 1;
    this.onopen?.();
  }
  message(data) {
    this.onmessage?.({ data });
  }
  fail() {
    this.onerror?.(new Event("error"));
  }
  end(code = 1006, reason = "offline") {
    this.readyState = 3;
    this.onclose?.({ code, reason });
  }
  send(value) {
    this.sent.push(value);
  }
  close(code, reason) {
    this.closed.push([code, reason]);
    this.readyState = 2;
  }
}

class FakeEventSource extends EventTarget {
  static instances = [];
  onopen = null;
  onmessage = null;
  onerror = null;
  closed = false;
  constructor(url, init) {
    super();
    this.url = url;
    this.withCredentials = init?.withCredentials ?? false;
    FakeEventSource.instances.push(this);
  }
  open() {
    this.onopen?.();
  }
  message(data, type = "message") {
    const event = new MessageEvent(type, {
      data,
      origin: "https://myrid.test",
      lastEventId: "event-1",
    });
    if (type === "message") this.onmessage?.(event);
    this.dispatchEvent(event);
  }
  fail() {
    this.onerror?.(new Event("error"));
  }
  close() {
    this.closed = true;
  }
}

test("WebSocket exposes state, JSON messages, send, and graceful close", () => {
  FakeWebSocket.instances.length = 0;
  const connection = createWebSocket("wss://myrid.test/live", {
    factory: (url, protocols) => new FakeWebSocket(url, protocols),
    reconnect: false,
  });
  const socket = FakeWebSocket.instances[0];
  assert.equal(connection.state().status, "connecting");
  socket.open();
  assert.equal(connection.state().status, "open");
  assert.equal(connection.send({ type: "update" }), true);
  assert.equal(socket.sent[0], '{"type":"update"}');
  let seen;
  connection.onMessage((message) => {
    seen = message;
  });
  socket.message('{"count":2}');
  assert.deepEqual(seen, { count: 2 });
  assert.deepEqual(connection.message(), { count: 2 });
  connection.close(1000, "done");
  assert.deepEqual(socket.closed, [[1000, "done"]]);
  assert.equal(connection.state().status, "closing");
  socket.end(1000, "done");
  assert.equal(connection.state().status, "closed");
});

test("WebSocket retries with bounded backoff and stops after manual close", async () => {
  FakeWebSocket.instances.length = 0;
  const connection = createWebSocket("wss://myrid.test/live", {
    factory: (url) => new FakeWebSocket(url),
    reconnect: { maxAttempts: 2, minDelayMs: 0, maxDelayMs: 0 },
  });
  FakeWebSocket.instances[0].end();
  assert.equal(connection.state().status, "reconnecting");
  await new Promise((resolve) => setTimeout(resolve, 0));
  assert.equal(FakeWebSocket.instances.length, 2);
  FakeWebSocket.instances[1].end();
  await new Promise((resolve) => setTimeout(resolve, 0));
  assert.equal(FakeWebSocket.instances.length, 3);
  FakeWebSocket.instances[2].end();
  assert.equal(connection.state().status, "closed");
  connection.dispose();
});

test("WebSocket validates and sends application heartbeats through its serializer", async () => {
  FakeWebSocket.instances.length = 0;
  assert.throws(
    () => createWebSocket("wss://myrid.test/live", {
      factory: (url) => new FakeWebSocket(url),
      heartbeat: { intervalMs: 0, message: "ping" },
    }),
    /Heartbeat intervalMs must be positive/,
  );
  const connection = createWebSocket("wss://myrid.test/live", {
    factory: (url) => new FakeWebSocket(url),
    reconnect: false,
    serialize: (message) => `wire:${message}`,
    heartbeat: { intervalMs: 2, message: "ping" },
  });
  const socket = FakeWebSocket.instances.at(-1);
  socket.open();
  await new Promise((resolve) => setTimeout(resolve, 8));
  assert(socket.sent.includes("wire:ping"));
  connection.dispose();
});

test("owner disposal closes transports and removes their message subscriptions", () => {
  FakeWebSocket.instances.length = 0;
  FakeEventSource.instances.length = 0;
  let websocket;
  let eventStream;
  let messages = 0;
  const owner = createOwner(() => {
    websocket = createWebSocket("wss://myrid.test/live", {
      factory: (url) => new FakeWebSocket(url),
      reconnect: false,
    });
    websocket.onMessage(() => {
      messages += 1;
    });
    eventStream = createEventStream("https://myrid.test/events", {
      factory: (url, init) => new FakeEventSource(url, init),
      reconnect: false,
    });
    eventStream.on("notice", () => {
      messages += 1;
    });
  });
  const socket = FakeWebSocket.instances[0];
  const source = FakeEventSource.instances[0];
  socket.message('"before"');
  source.message("before", "notice");
  assert.equal(messages, 2);
  owner.dispose();
  socket.message('"after"');
  source.message("after", "notice");
  assert.equal(messages, 2);
  assert.equal(websocket.state().status, "closed");
  assert.equal(source.closed, true);
  assert.equal(eventStream.state().status, "closed");
});

test("EventSource tracks messages, named events, credentials, and reconnect state", async () => {
  FakeEventSource.instances.length = 0;
  const connection = createEventStream("https://myrid.test/events", {
    withCredentials: true,
    factory: (url, init) => new FakeEventSource(url, init),
    reconnect: { maxAttempts: 1, minDelayMs: 0, maxDelayMs: 0 },
  });
  const source = FakeEventSource.instances[0];
  assert.equal(source.withCredentials, true);
  let received;
  connection.on("notice", (message) => {
    received = message;
  });
  source.open();
  source.message("hello", "notice");
  assert.equal(received?.data, "hello");
  assert.equal(received?.type, "notice");
  assert.equal(connection.message()?.id, "event-1");
  source.fail();
  assert.equal(source.closed, true);
  assert.equal(connection.state().status, "reconnecting");
  await new Promise((resolve) => setTimeout(resolve, 0));
  assert.equal(FakeEventSource.instances.length, 2);
  connection.close();
  assert.equal(connection.state().status, "closed");
  connection.dispose();
});
