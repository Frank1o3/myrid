// @ts-check

import { activeObserver, activeOwner, setActiveObserver } from "./context.js";
import { scheduleObserver } from "./scheduler.js";

/** @template T @typedef {{get: () => T, dispose: () => void}} Computed<T> */

/** @template T @param {() => T} calculate @returns {Computed<T>} */
export function computed(calculate) {
  if (typeof calculate !== "function") {
    throw new TypeError("computed expects a calculation function.");
  }
  if (activeOwner?.disposed) {
    throw new Error("Cannot create a computed value inside a disposed owner.");
  }
  const owner = activeOwner;
  /** @type {import("./context.js").ComputedObserver} */
  const observer = {
    kind: "computed",
    dependencies: new Set(),
    subscribers: new Set(),
    owner,
    dirty: true,
    running: false,
    disposed: false,
    run: () => {
      if (observer.dirty) recompute();
    },
    invalidate: () => {
      if (observer.disposed || observer.dirty) return;
      observer.dirty = true;
      if (observer.subscribers.size > 0) scheduleObserver(observer);
    },
    dispose: dispose,
  };
  owner?.children.add(observer);
  /** @type {T | undefined} */
  let value;
  let hasValue = false;

  /** Recompute and notify downstream observers only when the value changed. */
  function recompute() {
    if (observer.running) {
      throw new Error("A Myrid computed value cannot depend on itself.");
    }
    observer.running = true;
    for (const dependency of observer.dependencies) dependency.delete(observer);
    observer.dependencies.clear();
    const previousObserver = activeObserver;
    setActiveObserver(observer);
    let next;
    try {
      next = calculate();
    } finally {
      setActiveObserver(previousObserver);
      observer.running = false;
    }
    const changed = !hasValue || !Object.is(value, next);
    value = next;
    hasValue = true;
    observer.dirty = false;
    if (changed) {
      for (const subscriber of [...observer.subscribers]) {
        if (subscriber.kind === "computed") subscriber.invalidate();
        else subscriber.schedule();
      }
    }
  }

  function get() {
    if (observer.disposed)
      throw new Error("Cannot read a disposed Myrid computed value.");
    if (observer.dirty) recompute();
    if (activeObserver !== null && !activeObserver.disposed) {
      observer.subscribers.add(activeObserver);
      activeObserver.dependencies.add(observer.subscribers);
    }
    return /** @type {T} */ (value);
  }

  function dispose() {
    if (observer.disposed) return;
    observer.disposed = true;
    for (const dependency of observer.dependencies) dependency.delete(observer);
    observer.dependencies.clear();
    observer.subscribers.clear();
    owner?.children.delete(observer);
  }

  return Object.freeze({ get, dispose });
}
