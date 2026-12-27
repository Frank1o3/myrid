// @ts-check

import { onCleanup } from "@myrid/runtime";

/** @typedef {import("../types/index.d.ts").ReconnectOptions} ReconnectOptions */
/** @typedef {{maxAttempts: number, minDelayMs: number, maxDelayMs: number, factor: number}} NormalizedReconnectOptions */

/** @param {ReconnectOptions | false | undefined} value @returns {NormalizedReconnectOptions | false} */
export function normalizeReconnect(value) {
  if (value === false) return false;
  const settings = value ?? {};
  const normalized = {
    maxAttempts: settings.maxAttempts ?? 5,
    minDelayMs: settings.minDelayMs ?? 250,
    maxDelayMs: settings.maxDelayMs ?? 8000,
    factor: settings.factor ?? 2,
  };
  if (!Number.isInteger(normalized.maxAttempts) || normalized.maxAttempts < 0) {
    throw new RangeError(
      "Reconnect maxAttempts must be a non-negative integer.",
    );
  }
  if (
    !Number.isFinite(normalized.minDelayMs) ||
    normalized.minDelayMs < 0 ||
    !Number.isFinite(normalized.maxDelayMs) ||
    normalized.maxDelayMs < normalized.minDelayMs
  ) {
    throw new RangeError(
      "Reconnect delays must be finite and maxDelayMs must be at least minDelayMs.",
    );
  }
  if (!Number.isFinite(normalized.factor) || normalized.factor < 1) {
    throw new RangeError("Reconnect factor must be at least 1.");
  }
  return normalized;
}

/** @param {NormalizedReconnectOptions | false} policy @param {number} attempt @returns {number | undefined} */
export function reconnectDelay(policy, attempt) {
  if (policy === false || attempt > policy.maxAttempts) return undefined;
  return Math.min(
    policy.maxDelayMs,
    policy.minDelayMs * policy.factor ** Math.max(0, attempt - 1),
  );
}

/** @param {(() => void) | undefined} cleanup @param {boolean} enabled */
export function registerOwnerCleanup(cleanup, enabled) {
  if (!enabled || cleanup === undefined) return;
  try {
    onCleanup(cleanup);
  } catch (error) {
    if (
      !(error instanceof Error) ||
      !error.message.startsWith("onCleanup must be called")
    )
      throw error;
  }
}

/** @param {unknown} value @returns {string | ArrayBuffer | Blob} */
export function encodeMessage(value) {
  if (typeof value === "string") return value;
  if (value instanceof Blob || value instanceof ArrayBuffer) return value;
  if (ArrayBuffer.isView(value)) {
    return new Uint8Array(
      value.buffer,
      value.byteOffset,
      value.byteLength,
    ).slice().buffer;
  }
  const encoded = JSON.stringify(value);
  if (encoded === undefined)
    throw new TypeError("WebSocket message could not be serialized.");
  return encoded;
}

/** @param {MessageEvent} event */
export function decodeMessage(event) {
  if (typeof event.data !== "string") return event.data;
  try {
    return JSON.parse(event.data);
  } catch {
    return event.data;
  }
}
