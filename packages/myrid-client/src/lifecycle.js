// @ts-check

import { onCleanup } from "@myrid/runtime";

const NO_ACTIVE_OWNER_MESSAGE =
  "onCleanup must be called while a Myrid owner or effect is running.";

/**
 * Capture the active Myrid owner as a lazily created AbortSignal.
 *
 * The cleanup is registered once per client, rather than once per request.
 * Requests made by the same client share the resulting signal.
 *
 * If no owner or effect is active, the returned accessor yields undefined.
 *
 * @param {boolean} [enabled]
 * @returns {() => AbortSignal | undefined}
 */
export function captureOwnerSignal(enabled = true) {
  if (!enabled) {
    return () => undefined;
  }

  /** @type {AbortController | undefined} */
  let controller;

  let disposed = false;

  try {
    onCleanup(() => {
      disposed = true;
      controller?.abort();
    });
  } catch (error) {
    if (
      error instanceof Error &&
      error.message === NO_ACTIVE_OWNER_MESSAGE
    ) {
      return () => undefined;
    }

    throw error;
  }

  return () => {
    if (controller === undefined) {
      controller = new AbortController();
    }

    if (disposed && !controller.signal.aborted) {
      controller.abort();
    }

    return controller.signal;
  };
}

/**
 * Combine multiple optional abort signals.
 *
 * No controller is allocated when there are no signals. A single signal is
 * passed through directly. Multiple signals use one temporary controller.
 *
 * Event listeners are removed when the request settles or a source signal
 * aborts.
 *
 * @param {readonly (AbortSignal | undefined)[]} signals
 * @returns {{signal: AbortSignal | undefined, cleanup: () => void}}
 */
export function combineSignals(signals) {
  /** @type {AbortSignal[]} */
  const uniqueSignals = [];

  for (const signal of signals) {
    if (
      signal !== undefined &&
      !uniqueSignals.includes(signal)
    ) {
      uniqueSignals.push(signal);
    }
  }

  if (uniqueSignals.length === 0) {
    return {
      signal: undefined,
      cleanup() {},
    };
  }

  if (uniqueSignals.length === 1) {
    return {
      signal: uniqueSignals[0],
      cleanup() {},
    };
  }

  const controller = new AbortController();

  /** @type {Array<{signal: AbortSignal, listener: () => void}>} */
  const subscriptions = [];

  let cleaned = false;

  const cleanup = () => {
    if (cleaned) {
      return;
    }

    cleaned = true;

    for (const subscription of subscriptions) {
      subscription.signal.removeEventListener(
        "abort",
        subscription.listener,
      );
    }

    subscriptions.length = 0;
  };

  /**
   * @param {AbortSignal} source
   */
  const abortFrom = (source) => {
    if (!controller.signal.aborted) {
      controller.abort(source.reason);
    }

    cleanup();
  };

  for (const source of uniqueSignals) {
    if (source.aborted) {
      abortFrom(source);
      break;
    }

    const listener = () => abortFrom(source);

    source.addEventListener("abort", listener, {
      once: true,
    });

    subscriptions.push({
      signal: source,
      listener,
    });

    // Check again after listener registration.
    if (source.aborted) {
      abortFrom(source);
      break;
    }
  }

  if (controller.signal.aborted) {
    cleanup();
  }

  return {
    signal: controller.signal,
    cleanup,
  };
}
