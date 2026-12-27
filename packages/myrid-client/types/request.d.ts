import type { QueryParams } from "./query.js";

import type { ResponseFormat } from "./response.js";

/** Native HTTP method or another method supported by Fetch. */
export type HttpMethod = string;

/**
 * Request body accepted by the client.
 *
 * Native BodyInit values are passed to Fetch unchanged. Other object,
 * number, and boolean values are JSON serialized.
 */
export type RequestBody = BodyInit | object | number | boolean | null;

/** Configuration for a single request. */
export interface RequestOptions extends Omit<
  RequestInit,
  "method" | "headers" | "body" | "signal"
> {
  /** Request method. Defaults to GET. */
  readonly method?: HttpMethod;

  /** Headers that override client and default headers. */
  readonly headers?: HeadersInit;

  /** Query parameters appended to the URL. */
  readonly query?: QueryParams;

  /** Request body. Objects are JSON serialized when not native BodyInit. */
  readonly body?: RequestBody;

  /** Caller-provided cancellation signal. */
  readonly signal?: AbortSignal;

  /** Abort the request, including response parsing, after this many milliseconds. */
  readonly timeoutMs?: number;

  /**
   * Response parsing behavior.
   *
   * Defaults to auto, which detects JSON using Content-Type and otherwise
   * returns text.
   */
  readonly responseType?: ResponseFormat;
}

/** Options accepted by the convenience HTTP methods, except the method. */
export type ClientRequestOptions = Omit<RequestOptions, "method">;

/** Options accepted by GET, POST, PUT, and PATCH, excluding the body. */
export type RequestOptionsWithoutBody = Omit<RequestOptions, "method" | "body">;
