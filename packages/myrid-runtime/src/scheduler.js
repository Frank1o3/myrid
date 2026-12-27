// @ts-check

/** @typedef {import("./context.js").Observer} Observer */

let batchDepth = 0;
let flushing = false;
/** @type {Set<Observer>} */
const pending = new Set();

/** @param {Observer} observer */
export function scheduleObserver(observer) {
  if (observer.disposed) return;
  pending.add(observer);
  if (batchDepth === 0) flush();
}

/** @template T @param {() => T} callback @returns {T} Batch updates and flush observers once. */
export function batch(callback) {
  if (typeof callback !== "function") {
    throw new TypeError("batch expects a callback.");
  }
  batchDepth += 1;
  let result = /** @type {T} */ (undefined);
  /** @type {unknown} */
  let callbackError;
  let callbackFailed = false;
  try {
    result = callback();
  } catch (error) {
    callbackError = error;
    callbackFailed = true;
  } finally {
    batchDepth -= 1;
  }

  /** @type {unknown} */
  let flushError;
  let flushFailed = false;
  if (batchDepth === 0) {
    try {
      flush();
    } catch (error) {
      flushError = error;
      flushFailed = true;
    }
  }
  if (callbackFailed && flushFailed) {
    throw new AggregateError(
      [callbackError, flushError],
      "A Myrid batch callback and its updates failed.",
    );
  }
  if (callbackFailed) throw callbackError;
  if (flushFailed) throw flushError;
  return result;
}

function flush() {
  if (flushing || batchDepth > 0) return;
  flushing = true;
  /** @type {unknown[]} */
  const errors = [];
  let runs = 0;
  try {
    while (pending.size > 0) {
      if (runs >= 10000) {
        pending.clear();
        errors.push(
          new Error("Myrid reactive updates exceeded 10000 observer runs."),
        );
        break;
      }
      runs += 1;
      const observer = takeNext();
      if (observer === undefined || observer.disposed) continue;
      try {
        observer.run();
      } catch (error) {
        errors.push(error);
      }
    }
  } finally {
    flushing = false;
  }
  if (errors.length === 1) throw errors[0];
  if (errors.length > 1)
    throw new AggregateError(
      errors,
      "One or more Myrid reactive updates failed.",
    );
}

/** Computations settle before effects so consumers never observe a stale derived value. */
function takeNext() {
  for (const observer of pending) {
    if (observer.kind === "computed") {
      pending.delete(observer);
      return observer;
    }
  }
  const first = pending.values().next().value;
  if (first !== undefined) pending.delete(first);
  return first;
}
