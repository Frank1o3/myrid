// @ts-check

/** @typedef {() => void} Cleanup */

/** @typedef {OwnerScopeState | EffectObserver} OwnerNode */

/**
 * @typedef {object} OwnerScope
 * @property {(callback: () => void) => void} run
 * @property {(cleanup: Cleanup) => void} onCleanup
 * @property {(target: EventTarget, type: string, listener: EventListenerOrEventListenerObject, options?: AddEventListenerOptions) => void} listen
 * @property {() => void} dispose
 */

/**
 * @typedef {object} OwnerScopeState
 * @property {"owner"} kind
 * @property {OwnerNode | null} owner
 * @property {Set<OwnerNode>} children
 * @property {Cleanup[]} cleanups
 * @property {AbortController} abortController
 * @property {boolean} disposed
 */

/**
 * @typedef {object} EffectObserver
 * @property {"effect"} kind
 * @property {() => void} callback
 * @property {Set<Set<EffectObserver>>} dependencies
 * @property {Cleanup[]} cleanups
 * @property {Set<OwnerNode>} children
 * @property {OwnerNode | null} owner
 * @property {boolean} running
 * @property {boolean} pending
 * @property {boolean} disposed
 * @property {() => void} run
 * @property {() => void} dispose
 */

/** @template T @typedef {{get: () => T, set: (value: T) => void, update: (updater: (current: T) => T) => void}} Signal */

const MAX_SYNCHRONOUS_EFFECT_RUNS = 100;

/** @type {EffectObserver | null} */
let activeObserver = null;

/** @type {OwnerNode | null} */
let activeOwner = null;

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
 * Run a callback immediately and track the signals it reads.
 *
 * Effects created during an effect callback belong to that effect. Effects
 * created in an owner setup or `run` callback belong to that owner instead.
 * Child effects and cleanup callbacks are released before each rerun.
 *
 * @param {() => void} callback
 * @returns {() => void} A disposer for this effect.
 */
export function effect(callback) {
  if (typeof callback !== "function") {
    throw new TypeError("effect expects a function.");
  }
  if (activeOwner?.disposed) {
    throw new Error("Cannot create an effect inside a disposed owner.");
  }

  const owner = activeOwner;
  /** @type {EffectObserver} */
  const observer = {
    kind: "effect",
    callback,
    dependencies: new Set(),
    cleanups: [],
    children: new Set(),
    owner,
    running: false,
    pending: false,
    disposed: false,
    run: () => runObserver(observer),
    dispose: () => disposeObserver(observer),
  };
  owner?.children.add(observer);

  try {
    observer.run();
  } catch (error) {
    try {
      observer.dispose();
    } catch (cleanupError) {
      throw new AggregateError(
        [error, cleanupError],
        "The initial Myrid effect and its cleanup both failed.",
      );
    }
    throw error;
  }

  return () => observer.dispose();
}

/**
 * Register cleanup for the currently running effect or owner callback.
 *
 * @param {Cleanup} cleanup
 */
export function onCleanup(cleanup) {
  validateCleanup(cleanup);
  if (activeOwner === null || activeOwner.disposed) {
    throw new Error("onCleanup must be called while a Myrid owner or effect is running.");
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
  activeOwner = owner;
  activeObserver = null;
  try {
    callback();
  } finally {
    activeOwner = previousOwner;
    activeObserver = previousObserver;
  }
}

/** @param {EffectObserver} observer */
function runObserver(observer) {
  if (observer.disposed) return;
  if (observer.running) {
    observer.pending = true;
    return;
  }

  observer.running = true;
  /** @type {unknown[]} */
  const errors = [];
  let runs = 0;
  try {
    do {
      if (runs >= MAX_SYNCHRONOUS_EFFECT_RUNS) {
        errors.push(
          new Error(`An effect exceeded ${MAX_SYNCHRONOUS_EFFECT_RUNS} synchronous reruns.`),
        );
        break;
      }
      runs += 1;
      observer.pending = false;

      for (const dependency of observer.dependencies) dependency.delete(observer);
      observer.dependencies.clear();

      disposeChildren(observer, errors);
      runCleanups(observer.cleanups, errors);

      if (observer.disposed || errors.length > 0) break;

      const previousObserver = activeObserver;
      const previousOwner = activeOwner;
      activeObserver = observer;
      activeOwner = observer;
      try {
        observer.callback();
      } catch (error) {
        errors.push(error);
      } finally {
        activeObserver = previousObserver;
        activeOwner = previousOwner;
      }
      if (errors.length > 0) break;
    } while (observer.pending && !observer.disposed);
  } finally {
    observer.running = false;
  }

  throwCaptured(errors, "A Myrid effect failed.");
}

/** @param {EffectObserver} observer */
function disposeObserver(observer) {
  if (observer.disposed) return;
  observer.disposed = true;
  /** @type {unknown[]} */
  const errors = [];

  disposeChildren(observer, errors);

  for (const dependency of observer.dependencies) dependency.delete(observer);
  observer.dependencies.clear();

  runCleanups(observer.cleanups, errors);

  observer.owner?.children.delete(observer);
  throwCaptured(errors, "One or more Myrid effect cleanups failed.");
}

/** @param {OwnerScopeState} owner */
function disposeOwner(owner) {
  if (owner.disposed) return;
  owner.disposed = true;
  /** @type {unknown[]} */
  const errors = [];

  try {
    owner.abortController.abort();
  } catch (error) {
    errors.push(error);
  }

  disposeChildren(owner, errors);
  runCleanups(owner.cleanups, errors);
  owner.owner?.children.delete(owner);
  throwCaptured(errors, "One or more Myrid owner cleanups failed.");
}

/** @param {OwnerNode} owner @param {unknown[]} errors */
function disposeChildren(owner, errors) {
  for (const child of [...owner.children].reverse()) {
    captureError(() => disposeNode(child), errors);
  }
  owner.children.clear();
}

/** @param {OwnerNode} node */
function disposeNode(node) {
  if (node.kind === "effect") {
    disposeObserver(node);
  } else {
    disposeOwner(node);
  }
}

/** @param {Cleanup[]} cleanups @param {unknown[]} errors */
function runCleanups(cleanups, errors) {
  for (const cleanup of cleanups.splice(0).reverse()) {
    captureError(() => runCleanup(cleanup), errors);
  }
}

/** @param {Cleanup} cleanup */
function runCleanup(cleanup) {
  const previousObserver = activeObserver;
  const previousOwner = activeOwner;
  activeObserver = null;
  activeOwner = null;
  try {
    cleanup();
  } finally {
    activeObserver = previousObserver;
    activeOwner = previousOwner;
  }
}

/** @param {() => void} callback @param {unknown[]} errors */
function captureError(callback, errors) {
  try {
    callback();
  } catch (error) {
    errors.push(error);
  }
}

/** @param {unknown[]} errors @param {string} message */
function throwCaptured(errors, message) {
  if (errors.length === 1) throw errors[0];
  if (errors.length > 1) throw new AggregateError(errors, message);
}
