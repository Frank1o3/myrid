// @ts-check

import { effect } from "./effect.js";
import { onCleanup } from "./owner.js";
import { untrack } from "./reactivity.js";
import { signal } from "./signal.js";

const ABORTED = Symbol("myrid.resource.aborted");

/** @template T @typedef {{status: "pending", data?: T, refreshing: boolean} | {status: "success", data: T, refreshing: boolean} | {status: "error", error: unknown, data?: T, refreshing: false} | {status: "cancelled", reason?: unknown, data?: T, refreshing: false}} ResourceState<T> */
/** @template T @typedef {{state: () => ResourceState<T>, data: () => T | undefined, loading: () => boolean, error: () => unknown, refetch: () => void, cancel: (reason?: unknown) => void, dispose: () => void}} Resource<T> */

/** A resource request exceeded its configured time limit. */
export class ResourceTimeoutError extends Error {
  /** @param {number} timeoutMs */
  constructor(timeoutMs) {
    super(`Myrid resource timed out after ${timeoutMs} ms.`);
    this.name = "ResourceTimeoutError";
  }
}

/**
 * Create an owner-scoped asynchronous value driven by a reactive key.
 * Obsolete requests are aborted and cannot publish late results.
 *
 * @template K, T
 * @param {() => K} source
 * @param {(key: K, context: {signal: AbortSignal, attempt: number}) => T | Promise<T>} fetcher
 * @param {{keepPreviousData?: boolean, timeoutMs?: number, retries?: number, retryDelayMs?: number}} [options]
 * @returns {Resource<T>}
 */
export function resource(source, fetcher, options = {}) {
  if (typeof source !== "function" || typeof fetcher !== "function") {
    throw new TypeError("resource expects a source getter and a fetcher.");
  }
  if (
    options.timeoutMs !== undefined &&
    (!Number.isFinite(options.timeoutMs) || options.timeoutMs <= 0)
  ) {
    throw new RangeError(
      "Resource timeoutMs must be a positive finite number.",
    );
  }
  const retries = options.retries ?? 0;
  const retryDelayMs = options.retryDelayMs ?? 0;
  if (!Number.isInteger(retries) || retries < 0)
    throw new RangeError("Resource retries must be a non-negative integer.");
  if (!Number.isFinite(retryDelayMs) || retryDelayMs < 0)
    throw new RangeError("Resource retryDelayMs must be non-negative.");

  const current = signal(
    /** @type {ResourceState<T>} */ ({ status: "pending", refreshing: false }),
  );
  /** @type {AbortController | undefined} */
  let controller;
  let generation = 0;
  let disposed = false;

  const stop = effect(() => {
    const key = source();
    void start(key);
    onCleanup(() => cancelRequest(false));
  });

  /** @param {K} key */
  async function start(key) {
    cancelRequest(false);
    const request = ++generation;
    const nextController = new AbortController();
    controller = nextController;
    const previous = untrack(() => current.get());
    const hasPrevious = "data" in previous && options.keepPreviousData === true;
    const previousData = hasPrevious ? previous.data : undefined;
    if (hasPrevious) {
      current.set(
        /** @type {ResourceState<T>} */ ({
          status: "success",
          data: /** @type {T} */ (previousData),
          refreshing: true,
        }),
      );
    } else {
      current.set({ status: "pending", refreshing: false });
    }

    let timeoutError;
    let timeoutId;
    /** @type {(() => void) | undefined} */
    let removeAbortListener;
    const abortPromise = new Promise((resolve) => {
      const abort = () => resolve(ABORTED);
      if (nextController.signal.aborted) {
        abort();
      } else {
        nextController.signal.addEventListener("abort", abort, { once: true });
        removeAbortListener = () =>
          nextController.signal.removeEventListener("abort", abort);
      }
    });
    /** @type {((reason: unknown) => void) | undefined} */
    let timeoutReject;
    const timeoutPromise =
      options.timeoutMs === undefined
        ? undefined
        : new Promise((_, reject) => {
            timeoutReject = reject;
          });
    if (options.timeoutMs !== undefined) {
      timeoutId = setTimeout(() => {
        timeoutError = new ResourceTimeoutError(
          /** @type {number} */ (options.timeoutMs),
        );
        nextController.abort(timeoutError);
        timeoutReject?.(timeoutError);
      }, options.timeoutMs);
    }
    try {
      for (let attempt = 0; ; attempt += 1) {
        try {
          const requestPromise = Promise.resolve().then(() =>
            fetcher(key, { signal: nextController.signal, attempt }),
          );
          const pending =
            timeoutPromise === undefined
              ? Promise.race([requestPromise, abortPromise])
              : Promise.race([requestPromise, abortPromise, timeoutPromise]);
          const data = await pending;
          if (timeoutError !== undefined) throw timeoutError;
          if (data === ABORTED) return;
          if (
            disposed ||
            request !== generation ||
            nextController.signal.aborted
          )
            return;
          current.set({ status: "success", data, refreshing: false });
          return;
        } catch (error) {
          if (disposed || request !== generation) return;
          if (timeoutError !== undefined) throw timeoutError;
          if (nextController.signal.aborted) return;
          if (attempt >= retries) throw error;
          if (retryDelayMs > 0)
            await waitForRetry(retryDelayMs, nextController.signal);
        }
      }
    } catch (error) {
      if (!disposed && request === generation) {
        const data = hasPrevious
          ? { data: /** @type {T} */ (previousData) }
          : {};
        current.set(
          /** @type {ResourceState<T>} */ ({
            status: "error",
            error,
            ...data,
            refreshing: false,
          }),
        );
      }
    } finally {
      if (timeoutId !== undefined) clearTimeout(timeoutId);
      removeAbortListener?.();
      if (controller === nextController) controller = undefined;
    }
  }

  /** @param {boolean} updateState @param {unknown} [reason] */
  function cancelRequest(updateState, reason) {
    generation += 1;
    const pendingController = controller;
    controller = undefined;
    pendingController?.abort(reason);
    if (updateState && pendingController !== undefined && !disposed) {
      const previous = untrack(() => current.get());
      const data = "data" in previous ? { data: previous.data } : {};
      current.set(
        /** @type {ResourceState<T>} */ ({
          status: "cancelled",
          reason,
          ...data,
          refreshing: false,
        }),
      );
    }
  }

  return Object.freeze({
    state: () => current.get(),
    data: () => current.get().data,
    loading: () => {
      const state = current.get();
      return state.status === "pending" || state.refreshing;
    },
    error: () => {
      const state = current.get();
      return state.status === "error" ? state.error : undefined;
    },
    refetch() {
      if (!disposed) void start(untrack(source));
    },
    cancel(reason) {
      cancelRequest(true, reason);
    },
    dispose() {
      if (disposed) return;
      disposed = true;
      cancelRequest(false);
      stop();
    },
  });
}

/** @param {number} milliseconds @param {AbortSignal} signal */
/** @param {number} milliseconds @param {AbortSignal} signal @returns {Promise<void>} */
function waitForRetry(milliseconds, signal) {
  return new Promise((resolve, reject) => {
    if (signal.aborted) {
      reject(signal.reason);
      return;
    }
    const timer = setTimeout(done, milliseconds);
    function done() {
      signal.removeEventListener("abort", aborted);
      resolve();
    }
    function aborted() {
      clearTimeout(timer);
      signal.removeEventListener("abort", aborted);
      reject(signal.reason);
    }
    signal.addEventListener("abort", aborted, { once: true });
  });
}
