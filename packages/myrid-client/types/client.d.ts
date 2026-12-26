import type {
  ClientRequestOptions,
  RequestBody,
  RequestOptions,
  RequestOptionsWithoutBody,
} from "./request.js";

import type {
  ClientResponse,
} from "./response.js";

/** Accepted request URL input. */
export type RequestInput = string | URL;

/** Configuration used to create an HTTP client. */
export interface ClientOptions {
  /** Base URL for relative request paths. */
  readonly baseURL?: string;

  /** Headers applied to every request. */
  readonly headers?: HeadersInit;

  /** Default Fetch credentials behavior. */
  readonly credentials?: RequestCredentials;

  /** Defaults applied before per-request configuration. */
  readonly defaults?: RequestOptions;

  /**
   * Associate this client with the active Myrid owner when created.
   *
   * Defaults to true. The client must be created inside the owner it should
   * follow. A client created outside an owner remains unscoped.
   */
  readonly ownerCancellation?: boolean;
}

/** A configured native-browser HTTP client. */
export interface Client {
  /**
   * Execute a request and preserve response metadata.
   *
   * T is a compile-time response contract, not a runtime validator.
   */
  request<T = unknown>(
    input: RequestInput,
    options?: RequestOptions,
  ): Promise<ClientResponse<T>>;

  /** Send GET and return the parsed response data. */
  get<T = unknown>(
    input: RequestInput,
    options?: RequestOptionsWithoutBody,
  ): Promise<T>;

  /** Send POST and return the parsed response data. */
  post<T = unknown>(
    input: RequestInput,
    body?: RequestBody,
    options?: RequestOptionsWithoutBody,
  ): Promise<T>;

  /** Send PUT and return the parsed response data. */
  put<T = unknown>(
    input: RequestInput,
    body?: RequestBody,
    options?: RequestOptionsWithoutBody,
  ): Promise<T>;

  /** Send PATCH and return the parsed response data. */
  patch<T = unknown>(
    input: RequestInput,
    body?: RequestBody,
    options?: RequestOptionsWithoutBody,
  ): Promise<T>;

  /** Send DELETE and return the parsed response data. */
  delete<T = unknown>(
    input: RequestInput,
    options?: ClientRequestOptions,
  ): Promise<T>;
}

/** Create a configured browser HTTP client. */
export declare function createClient(
  options?: ClientOptions,
): Client;
