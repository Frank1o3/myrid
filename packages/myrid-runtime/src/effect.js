// @ts-check

import {
  activeObserver,
  activeOwner,
  setActiveObserver,
  setActiveOwner,
} from "./context.js";
import { disposeChildren, disposeObserver, runCleanups } from "./disposal.js";
import { routeError, throwCaptured } from "./errors.js";
import { scheduleObserver } from "./scheduler.js";

/** @typedef {import("./context.js").EffectObserver} EffectObserver */

const MAX_SYNCHRONOUS_EFFECT_RUNS = 100;

/**
 * Run a callback immediately and track the signals it reads.
 *
 * Effects created during an effect callback belong to that effect. Effects
 * created in an owner setup or `run` callback belong to that owner instead.
 * Child effects and cleanup callbacks are released before each rerun.
 *
 * @param {() => void} callback
 * @param {{phase?: "sync" | "microtask" | "layout" | "post"}} [options]
 * @returns {() => void} A disposer for this effect.
 */
export function effect(callback, options = {}) {
  if (typeof callback !== "function") {
    throw new TypeError("effect expects a function.");
  }
  const phase = options.phase ?? "sync";
  if (!["sync", "microtask", "layout", "post"].includes(phase)) {
    throw new TypeError(`Unsupported Myrid effect phase '${phase}'.`);
  }
  if (activeOwner?.disposed) {
    throw new Error("Cannot create an effect inside a disposed owner.");
  }

  const owner = activeOwner;
  /** @param {EffectObserver} current */
  const schedule = (current) => {
    if (phase === "sync") {
      scheduleObserver(current);
      return;
    }
    if (current.scheduled || current.disposed) return;
    current.scheduled = true;
    const run = () => {
      current.scheduled = false;
      current.cancelScheduled = undefined;
      scheduleObserver(current);
    };
    if (phase === "layout" && typeof requestAnimationFrame === "function") {
      const frame = requestAnimationFrame(run);
      current.cancelScheduled = () => cancelAnimationFrame(frame);
    } else if (phase === "post") {
      if (typeof requestAnimationFrame === "function") {
        const frame = requestAnimationFrame(() => {
          current.cancelScheduled = undefined;
          if (current.disposed) return;
          const timer = setTimeout(run, 0);
          current.cancelScheduled = () => clearTimeout(timer);
        });
        current.cancelScheduled = () => cancelAnimationFrame(frame);
      } else {
        const timer = setTimeout(run, 0);
        current.cancelScheduled = () => clearTimeout(timer);
      }
    } else {
      queueMicrotask(run);
    }
  };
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
    scheduled: false,
    cancelScheduled: undefined,
    disposed: false,
    run: () => runObserver(observer),
    schedule: () => schedule(observer),
    dispose: () => disposeObserver(observer),
  };
  owner?.children.add(observer);

  try {
    runObserver(observer);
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
          new Error(
            `An effect exceeded ${MAX_SYNCHRONOUS_EFFECT_RUNS} synchronous reruns.`,
          ),
        );
        break;
      }
      runs += 1;
      observer.pending = false;

      for (const dependency of observer.dependencies)
        dependency.delete(observer);
      observer.dependencies.clear();

      disposeChildren(observer, errors);
      runCleanups(observer.cleanups, errors);

      if (observer.disposed || errors.length > 0) break;

      const previousObserver = activeObserver;
      const previousOwner = activeOwner;
      setActiveObserver(observer);
      setActiveOwner(observer);
      try {
        observer.callback();
      } catch (error) {
        errors.push(error);
      } finally {
        setActiveObserver(previousObserver);
        setActiveOwner(previousOwner);
      }
      if (errors.length > 0) break;
    } while (observer.pending && !observer.disposed);
  } finally {
    observer.running = false;
  }

  const unhandled = [];
  for (const error of errors) {
    const routed = routeError(observer.owner, error);
    if (!routed.handled) unhandled.push(routed.error);
  }
  throwCaptured(unhandled, "A Myrid effect failed.");
}
