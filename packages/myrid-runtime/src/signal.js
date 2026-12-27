// @ts-check

import { activeObserver } from "./context.js";
import { batch } from "./scheduler.js";

/** @template T @typedef {{get: () => T, set: (value: T) => void, update: (updater: (current: T) => T) => void}} Signal */

/**
 * Create a signal with an explicit getter and setter.
 *
 * @template T
 * @param {T} initialValue
 * @returns {Signal<T>}
 */
export function signal(initialValue) {
  let value = initialValue;
  /** @type {Set<import("./context.js").Observer>} */
  const subscribers = new Set();

  const get = () => {
    if (activeObserver !== null && !activeObserver.disposed) {
      subscribers.add(activeObserver);
      activeObserver.dependencies.add(subscribers);
    }
    return value;
  };

  /** @param {T} nextValue */
  const set = (nextValue) => {
    if (Object.is(value, nextValue)) return;
    value = nextValue;

    batch(() => {
      for (const subscriber of [...subscribers]) {
        if (subscriber.kind === "computed") subscriber.invalidate();
        else subscriber.schedule();
      }
    });
  };

  /** @param {(current: T) => T} updater */
  const update = (updater) => {
    if (typeof updater !== "function") {
      throw new TypeError("signal.update expects a function.");
    }
    set(updater(value));
  };

  return Object.freeze({ get, set, update });
}
