/** Supported response parsing strategies. */
export type ResponseFormat =
  | "auto"
  | "json"
  | "text"
  | "blob"
  | "arrayBuffer"
  | "formData"
  | "response";

/**
 * Parsed response data plus useful native response metadata.
 *
 * T is a TypeScript contract supplied by the caller. The client does not
 * perform runtime schema validation.
 */
export interface ClientResponse<T = unknown> {
  /** Parsed response data. */
  readonly data: T;

  /** HTTP status code. */
  readonly status: number;

  /** Native HTTP status text. */
  readonly statusText: string;

  /** Whether the response status is successful. */
  readonly ok: boolean;

  /** Final response URL. */
  readonly url: string;

  /** Whether Fetch followed a redirect. */
  readonly redirected: boolean;

  /** Native Response type. */
  readonly type: Response["type"];

  /** Copy of the native response headers. */
  readonly headers: Headers;

  /**
   * Native Response object.
   *
   * For parsed formats, the response body has already been consumed.
   */
  readonly raw: Response;
}
