// @ts-check

import { captureOwnerSignal } from "./lifecycle.js";
import { executeRequest } from "./request.js";

/** @typedef {import("../types/client.d.ts").ClientOptions} ClientOptions */
/** @typedef {import("../types/client.d.ts").Client} Client */
/** @typedef {import("../types/request.d.ts").RequestOptions} RequestOptions */
/** @typedef {import("../types/request.d.ts").RequestOptionsWithoutBody} RequestOptionsWithoutBody */
/** @typedef {import("../types/request.d.ts").ClientRequestOptions} ClientRequestOptions */
/** @typedef {import("../types/request.d.ts").RequestBody} RequestBody */

/**
 * Create a configured browser HTTP client.
 *
 * The client captures the active Myrid owner, if one exists, when it is
 * created. Requests made through the client share that owner's cancellation
 * lifecycle.
 *
 * @param {ClientOptions} [options]
 * @returns {Client}
 */
export function createClient(options = {}) {
  const headers =
    options.headers === undefined
      ? undefined
      : new Headers(options.headers);

  const defaultHeaders =
    options.defaults?.headers === undefined
      ? undefined
      : new Headers(options.defaults.headers);

  const defaults = Object.freeze({
    ...options.defaults,
    headers: defaultHeaders,
  });

  const config = Object.freeze({
    baseURL: options.baseURL,
    headers,
    credentials: options.credentials,
    defaults,
  });

  const getOwnerSignal = captureOwnerSignal(
    options.ownerCancellation !== false,
  );

  /**
   * Execute a request and preserve its response metadata.
   *
   * @template T
   * @param {string | URL} input
   * @param {RequestOptions} [requestOptions]
   * @returns {Promise<import("../types/response.d.ts").ClientResponse<T>>}
   */
  const request = (input, requestOptions = {}) =>
    executeRequest(
      input,
      config,
      requestOptions,
      getOwnerSignal(),
    );

  /**
   * Send a GET request.
   *
   * @template T
   * @param {string | URL} input
   * @param {RequestOptionsWithoutBody} [requestOptions]
   * @returns {Promise<T>}
   */
  const get = (input, requestOptions = {}) =>
    request(input, {
      ...requestOptions,
      method: "GET",
    }).then((response) => response.data);

  /**
   * Send a POST request.
   *
   * @template T
   * @param {string | URL} input
   * @param {RequestBody} [body]
   * @param {RequestOptionsWithoutBody} [requestOptions]
   * @returns {Promise<T>}
   */
  const post = (input, body, requestOptions = {}) =>
    request(input, {
      ...requestOptions,
      method: "POST",
      ...(body === undefined ? {} : { body }),
    }).then((response) => response.data);

  /**
   * Send a PUT request.
   *
   * @template T
   * @param {string | URL} input
   * @param {RequestBody} [body]
   * @param {RequestOptionsWithoutBody} [requestOptions]
   * @returns {Promise<T>}
   */
  const put = (input, body, requestOptions = {}) =>
    request(input, {
      ...requestOptions,
      method: "PUT",
      ...(body === undefined ? {} : { body }),
    }).then((response) => response.data);

  /**
   * Send a PATCH request.
   *
   * @template T
   * @param {string | URL} input
   * @param {RequestBody} [body]
   * @param {RequestOptionsWithoutBody} [requestOptions]
   * @returns {Promise<T>}
   */
  const patch = (input, body, requestOptions = {}) =>
    request(input, {
      ...requestOptions,
      method: "PATCH",
      ...(body === undefined ? {} : { body }),
    }).then((response) => response.data);

  /**
   * Send a DELETE request.
   *
   * The request options may include a body when the server supports one.
   *
   * @template T
   * @param {string | URL} input
   * @param {ClientRequestOptions} [requestOptions]
   * @returns {Promise<T>}
   */
  const remove = (input, requestOptions = {}) =>
    request(input, {
      ...requestOptions,
      method: "DELETE",
    }).then((response) => response.data);

  return Object.freeze({
    request,
    get,
    post,
    put,
    patch,
    delete: remove,
  });
}
