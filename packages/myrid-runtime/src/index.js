// @ts-check

/** @typedef {() => void} Cleanup */

/**
 * @typedef {object} EffectObserver
 * @property {() => void} callback
 * @property {Set<Set<EffectObserver>>} dependencies
 * @property {Cleanup[]} cleanups
 * @property {Set<EffectObserver>} children
 * @property {EffectObserver | null} owner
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
 * Run a callback immediately and track the signals it reads.
 *
 * Effects created during another effect are owned by that effect and are
 * disposed before their owner reruns or is disposed.
 *
 * @param {() => void} callback
 * @returns {() => void} A disposer for this effect.
 */
export function effect(callback) {
  if (typeof callback !== "function") {
    throw new TypeError("effect expects a function.");
  }
  if (activeObserver?.disposed) {
    throw new Error("Cannot create an effect inside a disposed effect.");
  }

  const owner = activeObserver;
  /** @type {EffectObserver} */
  const observer = {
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
 * Register cleanup for the current effect run.
 *
 * @param {Cleanup} cleanup
 */
export function onCleanup(cleanup) {
  if (typeof cleanup !== "function") {
    throw new TypeError("onCleanup expects a function.");
  }
  if (activeObserver === null || activeObserver.disposed) {
    throw new Error("onCleanup must be called while a Myrid effect is running.");
  }
  activeObserver.cleanups.push(cleanup);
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

      for (const child of [...observer.children]) {
        captureError(() => child.dispose(), errors);
      }
      observer.children.clear();

      for (const cleanup of observer.cleanups.splice(0)) {
        captureError(() => runCleanup(cleanup), errors);
      }

      if (observer.disposed) break;

      const previousObserver = activeObserver;
      activeObserver = observer;
      try {
        observer.callback();
      } catch (error) {
        errors.push(error);
      } finally {
        activeObserver = previousObserver;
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

  for (const child of [...observer.children]) {
    captureError(() => child.dispose(), errors);
  }
  observer.children.clear();

  for (const dependency of observer.dependencies) dependency.delete(observer);
  observer.dependencies.clear();

  for (const cleanup of observer.cleanups.splice(0)) {
    captureError(() => runCleanup(cleanup), errors);
  }

  observer.owner?.children.delete(observer);
  throwCaptured(errors, "One or more Myrid effect cleanups failed.");
}

/** @param {Cleanup} cleanup */
function runCleanup(cleanup) {
  const previousObserver = activeObserver;
  activeObserver = null;
  try {
    cleanup();
  } finally {
    activeObserver = previousObserver;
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
