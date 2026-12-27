import assert from "node:assert/strict";
import test from "node:test";

import {
  createChildren,
  createContext,
  createOwner,
  computed,
  createReducer,
  batch,
  effect,
  listen,
  onCleanup,
  renderComponent,
  signal,
  untrack,
  useContext,
  withContext,
  resource,
  ResourceTimeoutError,
  shouldPreloadModules,
  scheduleModulePreloads,
  loadModuleWithStyles,
} from "../src/index.js";

test("computed values are lazy, chained, equality-aware, and owner-disposed", () => {
  const source = signal(2);
  let calculations = 0;
  const doubled = computed(() => {
    calculations += 1;
    return source.get() * 2;
  });
  const label = computed(() => `value:${doubled.get()}`);
  assert.equal(calculations, 0);
  assert.equal(label.get(), "value:4");
  assert.equal(calculations, 1);
  assert.equal(label.get(), "value:4");
  assert.equal(calculations, 1);

  let runs = 0;
  const parity = computed(() => source.get() % 2);
  const stop = effect(() => {
    parity.get();
    runs += 1;
  });
  source.set(4);
  assert.equal(calculations, 2);
  assert.equal(runs, 1);
  source.set(5);
  assert.equal(runs, 2);
  stop();
  doubled.dispose();
  assert.throws(() => doubled.get(), /disposed/);
});

test("batch groups nested writes and effects observe settled computed values", () => {
  const left = signal(1);
  const right = signal(2);
  const sum = computed(() => left.get() + right.get());
  const seen = [];
  effect(() => seen.push(sum.get()));
  batch(() => {
    left.set(3);
    batch(() => {
      right.set(4);
      left.set(5);
    });
    assert.equal(sum.get(), 9);
  });
  assert.deepEqual(seen, [3, 9]);
});

test("batch flushes updates after errors and preserves both callback and observer failures", () => {
  const value = signal(0);
  let runs = 0;
  effect(() => {
    value.get();
    runs += 1;
  });
  assert.throws(
    () =>
      batch(() => {
        value.set(1);
        throw new Error("batch callback failed");
      }),
    /batch callback failed/,
  );
  assert.equal(runs, 2);

  const stop = effect(() => {
    if (value.get() === 2) throw new Error("effect update failed");
  });
  assert.throws(
    () =>
      batch(() => {
        value.set(2);
        throw new Error("another callback failure");
      }),
    AggregateError,
  );
  stop();
});

test("untrack avoids adding dependencies while preserving surrounding tracking", () => {
  const tracked = signal(1);
  const incidental = signal(10);
  let runs = 0;
  let observed;
  effect(() => {
    observed = tracked.get() + untrack(() => incidental.get());
    runs += 1;
  });
  incidental.set(20);
  assert.equal(runs, 1);
  assert.equal(observed, 11);
  tracked.set(2);
  assert.equal(runs, 2);
  assert.equal(observed, 22);
});

test("createReducer dispatches through an ordinary reactive signal", () => {
  const state = createReducer(0, (current, action) => current + action);
  let observed;
  const stop = effect(() => {
    observed = state.get();
  });
  state.dispatch(2);
  state.dispatch(3);
  assert.equal(state.get(), 5);
  assert.equal(observed, 5);
  stop();
});

test("scheduled effects coalesce updates and can be disposed before a queued run", async () => {
  const value = signal(0);
  let runs = 0;
  const stop = effect(
    () => {
      value.get();
      runs += 1;
    },
    { phase: "microtask" },
  );
  value.set(1);
  value.set(2);
  assert.equal(runs, 1);
  await Promise.resolve();
  assert.equal(runs, 2);
  value.set(3);
  stop();
  await Promise.resolve();
  assert.equal(runs, 2);
});

test("post effects run after the microtask phase and cancel on disposal", async () => {
  const value = signal(0);
  const order = [];
  const stop = effect(
    () => {
      order.push(`post:${value.get()}`);
    },
    { phase: "post" },
  );
  effect(
    () => {
      order.push(`microtask:${value.get()}`);
    },
    { phase: "microtask" },
  );
  value.set(1);
  assert.deepEqual(order, ["post:0", "microtask:0"]);
  await Promise.resolve();
  assert.deepEqual(order, ["post:0", "microtask:0", "microtask:1"]);
  stop();
  await new Promise((resolve) => setTimeout(resolve, 0));
  assert.deepEqual(order, ["post:0", "microtask:0", "microtask:1"]);
});

test("contexts resolve the nearest active owner and clean up with provider scopes", () => {
  const theme = createContext("light");
  const values = [];
  const root = createOwner(() => {
    values.push(useContext(theme));
    withContext(theme, "dark", () => {
      values.push(useContext(theme));
      withContext(theme, "contrast", () => values.push(useContext(theme)));
      values.push(useContext(theme));
    });
    values.push(useContext(theme));
  });
  assert.deepEqual(values, ["light", "dark", "contrast", "dark", "light"]);
  root.dispose();
});

test("resource tracks reactive keys, aborts obsolete requests, and ignores stale results", async () => {
  const key = signal("first");
  /** @type {Map<string, {resolve: (value: string) => void, signal: AbortSignal}>} */
  const requests = new Map();
  const value = resource(
    () => key.get(),
    (requestKey, context) =>
      new Promise((resolve) => {
        requests.set(requestKey, { resolve, signal: context.signal });
      }),
  );
  assert.equal(value.state().status, "pending");
  await Promise.resolve();
  key.set("second");
  await Promise.resolve();
  assert.equal(requests.get("first")?.signal.aborted, true);
  requests.get("first")?.resolve("stale");
  requests.get("second")?.resolve("fresh");
  await new Promise((resolve) => setTimeout(resolve, 0));
  assert.deepEqual(value.state(), {
    status: "success",
    data: "fresh",
    refreshing: false,
  });
  value.dispose();
});

test("resource supports stale refresh state, explicit cancellation, and retry", async () => {
  const request = signal(0);
  let attempts = 0;
  const value = resource(
    () => request.get(),
    async (key, context) => {
      attempts += 1;
      if (attempts === 1) throw new Error("temporary");
      if (key === 2) return new Promise(() => {});
      return `ok:${context.attempt}`;
    },
    { retries: 1, keepPreviousData: true },
  );
  await new Promise((resolve) => setTimeout(resolve, 0));
  assert.equal(value.data(), "ok:1");
  request.set(1);
  assert.equal(value.state().refreshing, true);
  assert.equal(value.data(), "ok:1");
  await new Promise((resolve) => setTimeout(resolve, 0));
  assert.equal(value.data(), "ok:0");
  request.set(2);
  assert.equal(value.state().refreshing, true);
  value.cancel("not needed");
  assert.equal(value.state().status, "cancelled");
  value.dispose();
});

test("resource timeout ends even when the fetcher ignores its abort signal", async () => {
  const value = resource(
    () => "slow",
    () => new Promise(() => {}),
    { timeoutMs: 5 },
  );
  await new Promise((resolve) => setTimeout(resolve, 10));
  const state = value.state();
  assert.equal(state.status, "error");
  assert.equal(state.error instanceof ResourceTimeoutError, true);
  value.dispose();
});

test("adaptive delivery uses conservative network and data-saving decisions", () => {
  assert.equal(shouldPreloadModules("eager", { online: false }), true);
  assert.equal(
    shouldPreloadModules("progressive", { connection: { downlink: 20 } }),
    false,
  );
  assert.equal(
    shouldPreloadModules("adaptive", {
      connection: { saveData: true, downlink: 50 },
    }),
    false,
  );
  assert.equal(
    shouldPreloadModules("adaptive", {
      connection: { effectiveType: "2g", downlink: 8 },
    }),
    false,
  );
  assert.equal(
    shouldPreloadModules("adaptive", {
      connection: { effectiveType: "4g", rtt: 90, downlink: 8 },
    }),
    true,
  );
  assert.equal(shouldPreloadModules("adaptive", {}), false);
  assert.equal(
    shouldPreloadModules("adaptive", {
      online: false,
      connection: { downlink: 20 },
    }),
    false,
  );
});

test("schedules deduplicated native module and stylesheet preloads", () => {
  const previousDocument = globalThis.document;
  const previousIdleCallback = globalThis.requestIdleCallback;
  const links = [];
  globalThis.document = {
    createElement() {
      return {};
    },
    head: {
      append(link) {
        links.push(link);
      },
    },
  };
  globalThis.requestIdleCallback = (callback) => callback();
  try {
    scheduleModulePreloads(
      ["/lazy-module-test.js"],
      ["/lazy-style-test.css"],
      "eager",
    );
    scheduleModulePreloads(
      ["/lazy-module-test.js"],
      ["/lazy-style-test.css"],
      "eager",
    );
    assert.equal(links.length, 2);
    assert.deepEqual(
      links.map((link) => [link.rel, link.as]),
      [
        ["modulepreload", undefined],
        ["preload", "style"],
      ],
    );
  } finally {
    if (previousDocument === undefined) delete globalThis.document;
    else globalThis.document = previousDocument;
    if (previousIdleCallback === undefined)
      delete globalThis.requestIdleCallback;
    else globalThis.requestIdleCallback = previousIdleCallback;
  }
});

test("waits for lazy stylesheets before resolving a module and deduplicates requests", async () => {
  const previousDocument = globalThis.document;
  const links = [];
  globalThis.document = {
    baseURI: "https://myrid.test/",
    querySelectorAll() {
      return links.filter((link) => link.rel === "stylesheet");
    },
    createElement() {
      const listeners = new Map();
      return {
        sheet: null,
        addEventListener(type, callback) {
          listeners.set(type, callback);
        },
        fire(type) {
          listeners.get(type)?.();
          this.sheet = {};
        },
      };
    },
    head: {
      append(link) {
        links.push(link);
      },
    },
  };
  try {
    let moduleResolved = false;
    const first = loadModuleWithStyles(
      ["/lazy-style-runtime-test.css"],
      async () => "module",
    );
    const second = loadModuleWithStyles(
      ["/lazy-style-runtime-test.css"],
      async () => "cached module",
    );
    first.then(() => {
      moduleResolved = true;
    });
    await Promise.resolve();
    assert.equal(moduleResolved, false);
    assert.equal(links.length, 1);
    links[0].fire("load");
    assert.equal(await first, "module");
    assert.equal(await second, "cached module");
  } finally {
    if (previousDocument === undefined) delete globalThis.document;
    else globalThis.document = previousDocument;
  }
});

test("removes failed lazy stylesheets and permits a later retry", async () => {
  const previousDocument = globalThis.document;
  const links = [];
  globalThis.document = {
    baseURI: "https://myrid.test/",
    querySelectorAll() {
      return links.filter((link) => link.rel === "stylesheet" && !link.removed);
    },
    createElement() {
      const listeners = new Map();
      return {
        rel: "",
        sheet: null,
        removed: false,
        set href(value) {
          this.resolvedHref = new URL(value, "https://myrid.test/").href;
        },
        get href() {
          return this.resolvedHref;
        },
        addEventListener(type, callback) {
          listeners.set(type, callback);
        },
        fire(type) {
          listeners.get(type)?.();
          if (type === "load") this.sheet = {};
        },
        remove() {
          this.removed = true;
        },
      };
    },
    head: {
      append(link) {
        links.push(link);
      },
    },
  };
  try {
    const failed = loadModuleWithStyles(
      ["/retry-style-runtime-test.css"],
      async () => "failed module",
    );
    assert.equal(links.length, 1);
    links[0].fire("error");
    await assert.rejects(failed, /could not load stylesheet/);
    assert.equal(links[0].removed, true);

    const retried = loadModuleWithStyles(
      ["/retry-style-runtime-test.css"],
      async () => "retried module",
    );
    assert.equal(links.length, 2);
    links[1].fire("load");
    assert.equal(await retried, "retried module");
  } finally {
    if (previousDocument === undefined) delete globalThis.document;
    else globalThis.document = previousDocument;
  }
});

test("waits for an existing stylesheet link without appending a duplicate", async () => {
  const previousDocument = globalThis.document;
  const listeners = new Map();
  const existing = {
    rel: "stylesheet",
    href: "https://myrid.test/existing-style-runtime-test.css",
    sheet: null,
    addEventListener(type, callback) {
      listeners.set(type, callback);
    },
    fire(type) {
      listeners.get(type)?.();
      if (type === "load") this.sheet = {};
    },
  };
  let appended = 0;
  globalThis.document = {
    baseURI: "https://myrid.test/",
    querySelectorAll() {
      return [existing];
    },
    createElement() {
      throw new Error("an existing stylesheet should be reused");
    },
    head: {
      append() {
        appended += 1;
      },
    },
  };
  try {
    const module = loadModuleWithStyles(
      ["/existing-style-runtime-test.css"],
      async () => "module",
    );
    assert.equal(appended, 0);
    existing.fire("load");
    assert.equal(await module, "module");
  } finally {
    if (previousDocument === undefined) delete globalThis.document;
    else globalThis.document = previousDocument;
  }
});

test("root owners dispose owned effects and stop future runs", () => {
  const value = signal(0);
  let runs = 0;
  const owner = createOwner(() => {
    effect(() => {
      value.get();
      runs += 1;
    });
  });

  assert.equal(runs, 1);
  value.set(1);
  assert.equal(runs, 2);
  owner.dispose();
  owner.dispose();
  value.set(2);
  assert.equal(runs, 2);
});

test("nested owners and effects dispose recursively in documented order", () => {
  const log = [];
  const owner = createOwner((root) => {
    root.onCleanup(() => log.push("root first"));
    createOwner((child) => {
      child.onCleanup(() => log.push("child first"));
      child.onCleanup(() => log.push("child second"));
    });
    effect(() => {
      onCleanup(() => log.push("effect cleanup"));
    });
    root.onCleanup(() => log.push("root second"));
  });

  owner.dispose();

  assert.deepEqual(log, [
    "effect cleanup",
    "child second",
    "child first",
    "root second",
    "root first",
  ]);
});

test("cleanup failures do not stop later cleanup callbacks and disposal is idempotent", () => {
  const log = [];
  const owner = createOwner((scope) => {
    scope.onCleanup(() => log.push("first"));
    scope.onCleanup(() => {
      log.push("failure");
      throw new Error("cleanup failed");
    });
    scope.onCleanup(() => log.push("last"));
  });

  assert.throws(() => owner.dispose(), /cleanup failed/);
  owner.dispose();
  assert.deepEqual(log, ["last", "failure", "first"]);
});

test("owner.run gives later effects and nested owners the correct parent", () => {
  const value = signal(0);
  let runs = 0;
  const owner = createOwner(() => {});

  owner.run(() => {
    effect(() => {
      value.get();
      runs += 1;
    });
  });
  value.set(1);
  assert.equal(runs, 2);
  owner.dispose();
  value.set(2);
  assert.equal(runs, 2);
  assert.throws(() => owner.run(() => {}), /disposed/);
});

test("owner scopes remove native event listeners on disposal", () => {
  const target = new EventTarget();
  let calls = 0;
  const owner = createOwner((scope) => {
    scope.listen(target, "click", () => {
      calls += 1;
    });
  });

  target.dispatchEvent(new Event("click"));
  assert.equal(calls, 1);
  owner.dispose();
  target.dispatchEvent(new Event("click"));
  assert.equal(calls, 1);
});

test("failed owner setup disposes work created before the failure", () => {
  const value = signal(0);
  let effectRuns = 0;
  let cleanupRuns = 0;

  assert.throws(
    () =>
      createOwner(() => {
        effect(() => {
          value.get();
          effectRuns += 1;
          onCleanup(() => {
            cleanupRuns += 1;
          });
        });
        throw new Error("owner setup failed");
      }),
    /owner setup failed/,
  );

  value.set(1);
  assert.equal(effectRuns, 1);
  assert.equal(cleanupRuns, 1);
});

test("listen attaches to owners and effects, ignores nullish handlers, and validates input", () => {
  const target = new EventTarget();
  let ownerCalls = 0;
  let effectCalls = 0;

  const owner = createOwner(() => {
    listen(target, "ping", undefined);
    listen(target, "ping", null);
    listen(target, "ping", () => {
      ownerCalls += 1;
    });
    assert.throws(
      () => listen(target, "ping", /** @type {any} */ ("invalid")),
      TypeError,
    );
  });

  const trigger = signal(0);
  const stopEffect = effect(() => {
    trigger.get();
    listen(target, "ping", () => {
      effectCalls += 1;
    });
  });

  target.dispatchEvent(new Event("ping"));
  assert.equal(ownerCalls, 1);
  assert.equal(effectCalls, 1);

  trigger.set(1);
  target.dispatchEvent(new Event("ping"));
  assert.equal(ownerCalls, 2);
  assert.equal(effectCalls, 2);

  stopEffect();
  target.dispatchEvent(new Event("ping"));
  assert.equal(ownerCalls, 3);
  assert.equal(effectCalls, 2);

  owner.dispose();
  target.dispatchEvent(new Event("ping"));
  assert.equal(ownerCalls, 3);
  assert.throws(
    () => listen(target, "ping", () => {}),
    /active owner or effect/,
  );
});

test("createChildren is lazy and validates its callback", () => {
  let called = false;
  const content = createChildren(() => {
    called = true;
  });
  assert.equal(called, false);
  assert.equal(Object.isFrozen(content), true);
  assert.throws(() => createChildren(/** @type {any} */ (42)), TypeError);
});

test("renderComponent validates component reference and cleans up on error", () => {
  assert.throws(
    () => renderComponent(/** @type {any} */ ("not-a-component")),
    TypeError,
  );
  const value = signal(0);
  let runs = 0;
  let cleanups = 0;

  assert.throws(
    () =>
      renderComponent(() => {
        effect(() => {
          value.get();
          runs += 1;
          onCleanup(() => {
            cleanups += 1;
          });
        });
        throw new Error("component failed");
      }),
    /component failed/,
  );

  value.set(1);
  assert.equal(runs, 1);
  assert.equal(cleanups, 1);
});
