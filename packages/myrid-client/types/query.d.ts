/** A scalar query parameter value. */
export type QueryScalar =
  | string
  | number
  | boolean;

/** A scalar, nullish value, or array of scalar values. */
export type QueryValue =
  | QueryScalar
  | null
  | undefined
  | readonly (QueryScalar | null | undefined)[];

/**
 * Query parameters accepted by the client.
 *
 * Arrays become repeated query keys. Null and undefined values are skipped.
 */
export type QueryParams =
  | URLSearchParams
  | Readonly<Record<string, QueryValue>>;
