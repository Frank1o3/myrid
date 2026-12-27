/** A scalar query parameter value. */
export type QueryScalar = string | number | boolean;

/** A scalar, nullish value, nested object, or array of query values. */
export type QueryValue =
  QueryScalar | null | undefined | QueryObject | readonly QueryValue[];

/** Nested object query parameters use bracketed key paths. */
export interface QueryObject {
  readonly [key: string]: QueryValue;
}

/**
 * Query parameters accepted by the client.
 *
 * Arrays become repeated query keys. Null and undefined values are skipped.
 */
export type QueryParams = URLSearchParams | QueryObject;
