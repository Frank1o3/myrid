// @ts-check

import {
  activeOwner,
  activeObserver,
  setActiveOwner,
  setActiveObserver,
} from "./context.js";
import { removeNode } from "./dom.js";
import { createOwner, onCleanup } from "./owner.js";

/** @template T @typedef {{readonly id: symbol, readonly defaultValue: T}} Context<T> */

/** @template T @param {T} defaultValue @returns {Context<T>} */
export function createContext(defaultValue) {
  return Object.freeze({ id: Symbol("myrid.context"), defaultValue });
}

/** @template T @param {Context<T>} context @returns {T} */
export function useContext(context) {
  let current = activeOwner;
  while (current !== null) {
    if (current.kind === "owner" && current.contexts.has(context.id)) {
      return /** @type {T} */ (current.contexts.get(context.id));
    }
    current = current.owner;
  }
  return context.defaultValue;
}

/**
 * Run a subtree with a scoped context value. The provider is owned by the
 * caller, so nested component owners follow normal disposal.
 *
 * @template T, V
 * @param {Context<V>} context
 * @param {V} value
 * @param {() => T} render
 * @returns {T}
 */
export function withContext(context, value, render) {
  if (typeof render !== "function")
    throw new TypeError("withContext expects a render callback.");
  /** @type {T | undefined} */
  let result;
  createOwner(() => {
    const state = activeOwner;
    if (state === null || state.kind !== "owner")
      throw new Error("Context provider owner was not active.");
    state.contexts.set(context.id, value);
    result = render();
    if (typeof Node !== "undefined" && result instanceof Node) {
      const node = /** @type {Node} */ (result);
      onCleanup(() => removeNode(node));
    }
    state.cleanups.push(() => state.contexts.delete(context.id));
  });
  return /** @type {T} */ (result);
}

/** Schedule a lifecycle callback after the current synchronous render. */
/** @param {() => void | (() => void)} callback */
export function onMount(callback) {
  if (typeof callback !== "function")
    throw new TypeError("onMount expects a callback.");
  const owner = activeOwner;
  if (owner === null || owner.disposed)
    throw new Error("onMount must run inside an active owner.");
  queueMicrotask(() => {
    if (owner.disposed) return;
    const previousOwner = activeOwner;
    const previousObserver = activeObserver;
    setActiveOwner(owner);
    setActiveObserver(null);
    try {
      const cleanup = callback();
      if (cleanup !== undefined) {
        if (typeof cleanup !== "function")
          throw new TypeError(
            "onMount callbacks may return a cleanup function.",
          );
        owner.cleanups.push(cleanup);
      }
    } finally {
      setActiveOwner(previousOwner);
      setActiveObserver(previousObserver);
    }
  });
}
