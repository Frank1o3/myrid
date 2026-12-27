// @ts-check

import {
  activeObserver,
  activeOwner,
  setActiveObserver,
  setActiveOwner,
} from "./context.js";
import { disposeOwner } from "./disposal.js";

/** @typedef {import("./context.js").Cleanup} Cleanup */
/** @typedef {import("./context.js").OwnerScopeState} OwnerScopeState */

/**
 * @typedef {object} OwnerScope
 * @property {(callback: () => void) => void} run
 * @property {(cleanup: Cleanup) => void} onCleanup
 * @property {(target: EventTarget, type: string, listener: EventListenerOrEventListenerObject, options?: AddEventListenerOptions) => void} listen
 * @property {() => void} dispose
 */

/**
 * Create an owner scope and synchronously run its setup callback within it.
 * Nested scopes and effects created by the callback belong to the returned scope.
 *
 * Disposal aborts owned event listeners first, disposes children in reverse
 * creation order, then runs cleanup callbacks in reverse registration order.
 * All cleanup work is attempted even when an earlier cleanup throws.
 *
 * @param {(owner: OwnerScope) => void} callback
 * @returns {OwnerScope}
 */
export function createOwner(callback) {
  if (typeof callback !== "function") {
    throw new TypeError("createOwner expects a setup callback.");
  }
  if (activeOwner?.disposed) {
    throw new Error("Cannot create an owner inside a disposed owner.");
  }

  const parent = activeOwner;
  /** @type {OwnerScopeState} */
  const state = {
    kind: "owner",
    owner: parent,
    children: new Set(),
    cleanups: [],
    abortController: new AbortController(),
    contexts: new Map(),
    errorHandler: undefined,
    disposed: false,
  };
  parent?.children.add(state);

  /** @type {OwnerScope} */
  const owner = Object.freeze({
    run(task) {
      assertOwnerActive(state);
      return runInOwner(state, task);
    },
    onCleanup(cleanup) {
      assertOwnerActive(state);
      validateCleanup(cleanup);
      state.cleanups.push(cleanup);
    },
    listen(target, type, listener, options) {
      assertOwnerActive(state);
      target.addEventListener(type, listener, {
        ...options,
        signal: state.abortController.signal,
      });
    },
    dispose() {
      disposeOwner(state);
    },
  });

  try {
    runInOwner(state, () => callback(owner));
  } catch (error) {
    try {
      disposeOwner(state);
    } catch (cleanupError) {
      throw new AggregateError(
        [error, cleanupError],
        "Myrid owner setup and cleanup both failed.",
      );
    }
    throw error;
  }

  return owner;
}

/**
 * Register cleanup for the currently running effect or owner callback.
 *
 * @param {Cleanup} cleanup
 */
export function onCleanup(cleanup) {
  validateCleanup(cleanup);
  if (activeOwner === null || activeOwner.disposed) {
    throw new Error(
      "onCleanup must be called while a Myrid owner or effect is running.",
    );
  }
  activeOwner.cleanups.push(cleanup);
}

/** @param {OwnerScopeState} owner */
function assertOwnerActive(owner) {
  if (owner.disposed) {
    throw new Error("Cannot use a disposed Myrid owner.");
  }
}

/** @param {unknown} cleanup */
function validateCleanup(cleanup) {
  if (typeof cleanup !== "function") {
    throw new TypeError("cleanup registration expects a function.");
  }
}

/** @param {OwnerScopeState} owner @param {() => void} callback */
function runInOwner(owner, callback) {
  const previousOwner = activeOwner;
  const previousObserver = activeObserver;
  setActiveOwner(owner);
  setActiveObserver(null);
  try {
    callback();
  } finally {
    setActiveOwner(previousOwner);
    setActiveObserver(previousObserver);
  }
}
