// @ts-check

/**
 * Base error for Myrid client failures.
 */
export class ClientError extends Error {
  /**
   * @param {string} message
   * @param {unknown} [cause]
   */
  constructor(message, cause) {
    super(message, cause === undefined ? undefined : { cause });

    this.name = "ClientError";
  }
}

/**
 * An HTTP response whose status is not successful.
 */
export class HttpError extends ClientError {
  /**
   * @param {import("../types/response.d.ts").ClientResponse<unknown>} response
   * @param {unknown} [parseError]
   */
  constructor(response, parseError) {
    super(
      `HTTP ${response.status}${response.statusText ? ` ${response.statusText}` : ""} for ${response.url || "the request"}.`,
      parseError,
    );

    this.name = "HttpError";
    this.response = response;
    this.status = response.status;
    this.data = response.data;

    if (parseError !== undefined) {
      this.parseError = parseError;
    }
  }
}

/**
 * A request that failed before receiving an HTTP response.
 */
export class NetworkError extends ClientError {
  /**
   * @param {string} url
   * @param {unknown} cause
   */
  constructor(url, cause) {
    super(`Network request failed for ${url}.`, cause);

    this.name = "NetworkError";
    this.url = url;
  }
}

/**
 * A request that was aborted by a signal or owner disposal.
 */
export class RequestAbortedError extends ClientError {
  /**
   * @param {string} url
   * @param {unknown} reason
   * @param {unknown} [cause]
   */
  constructor(url, reason, cause) {
    super(`Request was aborted for ${url}.`, cause ?? reason);

    this.name = "RequestAbortedError";
    this.url = url;
    this.reason = reason;
  }
}

/** A request exceeded its configured timeout. */
export class RequestTimeoutError extends ClientError {
  /** @param {string} url @param {number} timeoutMs @param {unknown} [cause] */
  constructor(url, timeoutMs, cause) {
    super(`Request timed out after ${timeoutMs} ms for ${url}.`, cause);
    this.name = "RequestTimeoutError";
    this.url = url;
    this.timeoutMs = timeoutMs;
  }
}

/**
 * A response that could not be parsed using the requested response format.
 */
export class ResponseParseError extends ClientError {
  /**
   * @param {Response} response
   * @param {unknown} data
   * @param {unknown} cause
   */
  constructor(response, data, cause) {
    super(
      `Failed to parse the response from ${response.url || "the request"}.`,
      cause,
    );

    this.name = "ResponseParseError";
    this.response = response;
    this.data = data;
    this.status = response.status;
    this.url = response.url;
  }
}
