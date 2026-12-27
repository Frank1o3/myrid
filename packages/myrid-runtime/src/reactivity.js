// @ts-check

import { activeObserver, setActiveObserver } from "./context.js";
import { batch } from "./scheduler.js";
import { signal } from "./signal.js";

/** @template T @param {() => T} callback @returns {T} Run without tracking dependencies. */
export function untrack(callback) {
  if (typeof callback !== "function")
    throw new TypeError("untrack expects a callback.");
  const previous = activeObserver;
  setActiveObserver(null);
  try {
    return callback();
  } finally {
    setActiveObserver(previous);
  }
}

export { batch };

/**
 * Create signal-backed reducer state without adding a separate store layer.
 *
 * @template State, Action
 * @param {State} initialState
 * @param {(state: State, action: Action) => State} reduce
 * @returns {import("../types/index.d.ts").ReducerState<State, Action>}
 */
export function createReducer(initialState, reduce) {
  if (typeof reduce !== "function") {
    throw new TypeError("createReducer expects a reducer function.");
  }
  const state = signal(initialState);
  return Object.freeze({
    get: state.get,
    set: state.set,
    update: state.update,
    /** @param {Action} action */
    dispatch(action) {
      state.update((current) => reduce(current, action));
    },
  });
}
