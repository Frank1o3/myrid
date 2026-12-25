import assert from "node:assert/strict";
import test from "node:test";

import {
  createChildren,
  createOwner,
  effect,
  listen,
  onCleanup,
  renderComponent,
  signal,
} from "../src/index.js";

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
    assert.throws(() => listen(target, "ping", /** @type {any} */ ("invalid")), TypeError);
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
  assert.throws(() => listen(target, "ping", () => {}), /active owner or effect/);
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
  assert.throws(() => renderComponent(/** @type {any} */ ("not-a-component")), TypeError);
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
