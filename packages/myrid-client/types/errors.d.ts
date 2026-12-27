import type { ClientResponse } from "./response.js";

/** Base error for Myrid client failures. */
export declare class ClientError extends Error {
  constructor(message: string, cause?: unknown);
}

/** An HTTP response with an unsuccessful status code. */
export declare class HttpError extends ClientError {
  readonly response: ClientResponse<unknown>;
  readonly status: number;
  readonly data: unknown;
  readonly parseError?: unknown;
}

/** A request that failed before receiving an HTTP response. */
export declare class NetworkError extends ClientError {
  readonly url: string;
}

/** A request aborted by an explicit signal or owner disposal. */
export declare class RequestAbortedError extends ClientError {
  readonly url: string;
  readonly reason: unknown;
}

/** A request that exceeded its configured timeout. */
export declare class RequestTimeoutError extends ClientError {
  readonly url: string;
  readonly timeoutMs: number;
}

/** A response that failed to parse using the requested format. */
export declare class ResponseParseError extends ClientError {
  readonly response: Response;
  readonly data: unknown;
  readonly status: number;
  readonly url: string;
}
