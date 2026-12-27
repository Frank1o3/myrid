// @ts-check

import { activeOwner } from "./context.js";

/**
 * Attach an event listener owned by the active component owner or effect.
 * Nullish listeners are ignored so optional handler props work safely.
 *
 * @param {EventTarget} target
 * @param {string} type
 * @param {EventListenerOrEventListenerObject | null | undefined} listener
 * @param {AddEventListenerOptions} [options]
 */
export function listen(target, type, listener, options) {
  if (listener === null || listener === undefined) return;
  if (
    typeof listener !== "function" &&
    (typeof listener !== "object" || typeof listener.handleEvent !== "function")
  ) {
    throw new TypeError(
      "Myrid event listener must be a function or EventListenerObject.",
    );
  }
  const owner = activeOwner;
  if (owner === null || owner.disposed) {
    throw new Error(
      "Myrid event listeners must be registered inside an active owner or effect.",
    );
  }
  if (owner.kind === "owner") {
    target.addEventListener(type, listener, {
      ...options,
      signal: owner.abortController.signal,
    });
    return;
  }
  const controller = new AbortController();
  target.addEventListener(type, listener, {
    ...options,
    signal: controller.signal,
  });
  owner.cleanups.push(() => controller.abort());
}
