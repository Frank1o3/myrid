// @ts-check

import { activeObserver } from "./context.js";
import { captureError, throwCaptured } from "./errors.js";

/** @typedef {import("./context.js").EffectObserver} EffectObserver */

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
  /** @type {Set<EffectObserver>} */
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

    /** @type {unknown[]} */
    const errors = [];
    for (const subscriber of [...subscribers]) {
      captureError(() => subscriber.run(), errors);
    }
    throwCaptured(errors, "One or more Myrid effects failed during a signal update.");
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
