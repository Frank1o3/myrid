import assert from "node:assert/strict";
import test from "node:test";

import { createOwner } from "@myrid/runtime";
import {
  createClient,
  HttpError,
  NetworkError,
  RequestAbortedError,
  RequestTimeoutError,
  ResponseParseError,
} from "../src/index.js";

async function usingFetch(fetcher, callback) {
  const previous = globalThis.fetch;
  globalThis.fetch = fetcher;
  try {
    await callback();
  } finally {
    globalThis.fetch = previous;
  }
}

test("configured client serializes base URL, nested query, headers, and JSON methods", async () => {
  await usingFetch(
    async (url, init) => {
      assert.equal(
        url,
        "https://api.test/v2/items?tag=a&tag=b&filter%5Bowner%5D%5Bname%5D=Ada&filter%5Barchived%5D=false",
      );
      assert.equal(init.method, "POST");
      assert.equal(init.headers.get("x-client"), "myrid");
      assert.equal(init.headers.get("content-type"), "application/json");
      assert.equal(init.body, '{"title":"New item"}');
      return new Response('{"id":7}', {
        headers: { "content-type": "application/json" },
      });
    },
    async () => {
      const client = createClient({
        baseURL: "https://api.test/v2",
        headers: { "x-client": "myrid" },
      });
      const result = await client.post(
        "/items",
        { title: "New item" },
        {
          query: {
            tag: ["a", "b"],
            filter: { owner: { name: "Ada" }, archived: false },
          },
        },
      );
      assert.deepEqual(result, { id: 7 });
    },
  );
});

test("client parses text, binary, empty, and native responses", async () => {
  const responses = [
    new Response("plain", { headers: { "content-type": "text/plain" } }),
    new Response(new Uint8Array([1, 2, 3])),
    new Response(null, { status: 204 }),
    new Response("native"),
  ];
  await usingFetch(
    async () => responses.shift(),
    async () => {
      const client = createClient();
      assert.equal(await client.get("/text"), "plain");
      assert.deepEqual(
        [
          ...new Uint8Array(
            await client.get("/bytes", { responseType: "arrayBuffer" }),
          ),
        ],
        [1, 2, 3],
      );
      assert.equal(await client.get("/empty"), null);
      const response = await client.request("/native", {
        responseType: "response",
      });
      assert.equal(response.data instanceof Response, true);
      assert.equal(response.data.status, 200);
    },
  );
});

test("HTTP, network, and response parse failures retain useful error categories", async () => {
  await usingFetch(
    async (url) => {
      if (String(url).includes("http-error"))
        return new Response('{"reason":"no"}', { status: 403 });
      if (String(url).includes("bad-json"))
        return new Response("{ broken", {
          headers: { "content-type": "application/json" },
        });
      throw new Error("offline");
    },
    async () => {
      const client = createClient();
      await assert.rejects(
        client.get("/http-error"),
        (error) => error instanceof HttpError && error.status === 403,
      );
      await assert.rejects(client.get("/bad-json"), ResponseParseError);
      await assert.rejects(client.get("/network"), NetworkError);
    },
  );
});

test("explicit cancellation and owner disposal abort active requests", async () => {
  /** @type {AbortSignal[]} */
  const signals = [];
  await usingFetch(
    (_url, init) =>
      new Promise((_resolve, reject) => {
        signals.push(init.signal);
        init.signal.addEventListener(
          "abort",
          () => reject(init.signal.reason),
          { once: true },
        );
      }),
    async () => {
      const client = createClient({ ownerCancellation: false });
      const explicit = new AbortController();
      const rejected = client.get("/explicit", { signal: explicit.signal });
      explicit.abort("stop");
      await assert.rejects(rejected, RequestAbortedError);

      let ownedClient;
      const owner = createOwner(() => {
        ownedClient = createClient();
      });
      const owned = ownedClient.get("/owned");
      owner.dispose();
      await assert.rejects(owned, RequestAbortedError);
      assert.equal(signals[1].aborted, true);
    },
  );
});

test("timeouts abort native work and are distinguished from caller cancellation", async () => {
  await usingFetch(
    (_url, init) =>
      new Promise((_resolve, reject) => {
        init.signal.addEventListener(
          "abort",
          () => reject(init.signal.reason),
          { once: true },
        );
      }),
    async () => {
      const client = createClient();
      await assert.rejects(
        client.get("/slow", { timeoutMs: 5 }),
        RequestTimeoutError,
      );
      await assert.rejects(
        client.request("/bad-timeout", { timeoutMs: 0 }),
        RangeError,
      );
    },
  );
});

test("FormData uploads are passed through without overriding the multipart boundary", async () => {
  const data = new FormData();
  data.append("file", new Blob(["hello"], { type: "text/plain" }), "hello.txt");
  await usingFetch(
    async (_url, init) => {
      assert.equal(init.body, data);
      assert.equal(init.headers.has("content-type"), false);
      return new Response(null, { status: 204 });
    },
    async () => {
      await createClient().post("/upload", data);
    },
  );
});
