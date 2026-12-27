// @ts-check

import {
  HttpError,
  NetworkError,
  RequestAbortedError,
  RequestTimeoutError,
  ResponseParseError,
} from "./errors.js";

import { mergeHeaders, serializeBody } from "./headers.js";
import { combineSignals } from "./lifecycle.js";
import { buildRequestURL } from "./query.js";
import {
  assertResponseFormat,
  createClientResponse,
  readResponse,
} from "./response.js";

/** @typedef {import("../types/request.d.ts").RequestOptions} RequestOptions */

/**
 * @typedef {object} ClientRequestContext
 * @property {string | undefined} baseURL
 * @property {Headers | undefined} headers
 * @property {RequestCredentials | undefined} credentials
 * @property {RequestOptions} defaults
 */

/**
 * Execute one HTTP request.
 *
 * @template T
 * @param {string | URL} input
 * @param {ClientRequestContext} client
 * @param {RequestOptions} requestOptions
 * @param {AbortSignal | undefined} ownerSignal
 * @returns {Promise<import("../types/response.d.ts").ClientResponse<T>>}
 */
export async function executeRequest(
  input,
  client,
  requestOptions,
  ownerSignal,
) {
  const defaults = client.defaults;
  const options = requestOptions ?? {};

  const {
    method: defaultMethod,
    headers: defaultHeaders,
    query: defaultQuery,
    body: defaultBody,
    signal: defaultSignal,
    responseType: defaultResponseType,
    timeoutMs: defaultTimeoutMs,
    credentials: defaultCredentials,
    ...defaultFetchOptions
  } = defaults;

  const {
    method: requestMethod,
    headers: requestHeaders,
    query: requestQuery,
    body: requestBody,
    signal: requestSignal,
    responseType: requestResponseType,
    timeoutMs: requestTimeoutMs,
    credentials: requestCredentials,
    ...requestFetchOptions
  } = options;

  const method = (requestMethod ?? defaultMethod ?? "GET").toUpperCase();

  if (method.length === 0 || method.trim() !== method || /\s/.test(method)) {
    throw new TypeError(
      "The request method must be a valid non-empty method string.",
    );
  }

  const body = Object.prototype.hasOwnProperty.call(options, "body")
    ? requestBody
    : defaultBody;

  if (
    (method === "GET" || method === "HEAD") &&
    body !== undefined &&
    body !== null
  ) {
    throw new TypeError(`${method} requests cannot have a request body.`);
  }

  const headers = mergeHeaders(client.headers, defaultHeaders, requestHeaders);

  const serializedBody = serializeBody(body, headers);

  const url = buildRequestURL(input, client.baseURL, [
    defaultQuery,
    requestQuery,
  ]);

  const responseType = requestResponseType ?? defaultResponseType ?? "auto";

  assertResponseFormat(responseType);

  const timeoutMs = requestTimeoutMs ?? defaultTimeoutMs;
  if (
    timeoutMs !== undefined &&
    (!Number.isFinite(timeoutMs) || timeoutMs <= 0)
  ) {
    throw new RangeError("Request timeoutMs must be a positive finite number.");
  }
  const timeoutController =
    timeoutMs === undefined ? undefined : new AbortController();
  const combined = combineSignals([
    ownerSignal,
    defaultSignal,
    requestSignal,
    timeoutController?.signal,
  ]);
  const timeoutId =
    timeoutMs === undefined
      ? undefined
      : setTimeout(() => timeoutController?.abort(), timeoutMs);

  try {
    const fetchOptions = /** @type {RequestInit} */ ({
      ...defaultFetchOptions,
      ...requestFetchOptions,
      method,
      headers,
      body: serializedBody,
      signal: combined.signal,
      credentials:
        requestCredentials ?? defaultCredentials ?? client.credentials,
    });

    /** @type {Response} */
    let response;

    try {
      if (typeof globalThis.fetch !== "function") {
        throw new Error("The browser Fetch API is not available.");
      }

      response = await globalThis.fetch(url, fetchOptions);
    } catch (cause) {
      if (timeoutController?.signal.aborted) {
        throw new RequestTimeoutError(
          url,
          /** @type {number} */ (timeoutMs),
          cause,
        );
      }
      if (isAborted(combined.signal, cause)) {
        throw new RequestAbortedError(
          url,
          combined.signal?.reason ?? cause,
          cause,
        );
      }

      throw new NetworkError(url, cause);
    }

    let parsed;

    try {
      parsed = await readResponse(response, responseType);
    } catch (cause) {
      if (timeoutController?.signal.aborted) {
        throw new RequestTimeoutError(
          url,
          /** @type {number} */ (timeoutMs),
          cause,
        );
      }
      if (isAborted(combined.signal, cause)) {
        throw new RequestAbortedError(
          url,
          combined.signal?.reason ?? cause,
          cause,
        );
      }

      throw new ResponseParseError(response, undefined, cause);
    }

    if (combined.signal?.aborted) {
      if (timeoutController?.signal.aborted) {
        throw new RequestTimeoutError(url, /** @type {number} */ (timeoutMs));
      }
      throw new RequestAbortedError(url, combined.signal.reason);
    }

    const result = createClientResponse(response, parsed.data);

    if (!response.ok) {
      throw new HttpError(result, parsed.parseError);
    }

    if (parsed.parseError !== undefined) {
      throw new ResponseParseError(response, parsed.data, parsed.parseError);
    }

    return /** @type {import("../types/response.d.ts").ClientResponse<T>} */ (
      result
    );
  } finally {
    if (timeoutId !== undefined) clearTimeout(timeoutId);
    combined.cleanup();
  }
}

/**
 * Determine whether a failure represents an aborted request.
 *
 * @param {AbortSignal | undefined} signal
 * @param {unknown} error
 * @returns {boolean}
 */
function isAborted(signal, error) {
  if (signal?.aborted) {
    return true;
  }

  return (
    typeof error === "object" &&
    error !== null &&
    "name" in error &&
    error.name === "AbortError"
  );
}
