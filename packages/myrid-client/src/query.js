// @ts-check

/** @typedef {import("../types/query.d.ts").QueryParams} QueryParams */

/**
 * Resolve a request URL and append query parameter sources.
 *
 * Relative request paths are joined to baseURL when configured. Leading
 * slashes on request paths do not discard the baseURL path.
 *
 * @param {string | URL} input
 * @param {string | undefined} baseURL
 * @param {readonly (QueryParams | undefined)[]} queries
 * @returns {string}
 */
export function buildRequestURL(input, baseURL, queries) {
  const inputValue = input instanceof URL ? input.href : input;

  if (typeof inputValue !== "string" || inputValue.length === 0) {
    throw new TypeError("A request URL must be a non-empty string or URL.");
  }

  const isAbsolute =
    /^[a-z][a-z\d+.-]*:/i.test(inputValue) || inputValue.startsWith("//");

  /** @type {URL} */
  let url;

  if (isAbsolute) {
    url = new URL(inputValue, getBaseHref());
  } else if (baseURL !== undefined) {
    if (baseURL.length === 0) {
      throw new TypeError("baseURL cannot be an empty string.");
    }

    const base = new URL(baseURL, getBaseHref());

    if (base.search.length > 0 || base.hash.length > 0) {
      throw new TypeError("baseURL cannot contain a query string or hash.");
    }

    if (!base.pathname.endsWith("/")) {
      base.pathname += "/";
    }

    const relativePath = inputValue.replace(/^\/+/, "");
    url = new URL(relativePath, base);
  } else {
    url = new URL(inputValue, getBaseHref());
  }

  for (const query of queries) {
    if (query !== undefined) {
      appendQuery(url.searchParams, query);
    }
  }

  return url.href;
}

/**
 * Get a usable browser base URL.
 *
 * The fallback allows URL construction in environments that provide the
 * standard URL API but not document or location.
 *
 * @returns {string}
 */
function getBaseHref() {
  if (typeof document !== "undefined" && document.baseURI) {
    return document.baseURI;
  }

  if (typeof location !== "undefined" && location.href) {
    return location.href;
  }

  return "http://localhost/";
}

/**
 * Append one query parameter source.
 *
 * Scalar arrays use repeated parameter names. Nested objects use bracketed
 * paths (`filter[owner][name]`); arrays of objects use numeric bracket keys.
 *
 * @param {URLSearchParams} searchParams
 * @param {QueryParams} query
 */
function appendQuery(searchParams, query) {
  if (query instanceof URLSearchParams) {
    query.forEach((value, key) => {
      searchParams.append(key, value);
    });

    return;
  }

  for (const [key, value] of Object.entries(query))
    appendQueryValue(searchParams, key, value, new Set());
}

/**
 * Append one scalar query value.
 *
 * Null and undefined values are omitted.
 *
 * @param {URLSearchParams} searchParams
 * @param {string} key
 * @param {unknown} value
 * @param {Set<object>} ancestors
 */
function appendQueryValue(searchParams, key, value, ancestors) {
  if (value === null || value === undefined) {
    return;
  }

  if (Array.isArray(value)) {
    value.forEach((entry, index) => {
      if (entry !== null && typeof entry === "object") {
        appendQueryValue(searchParams, `${key}[${index}]`, entry, ancestors);
      } else {
        appendQueryValue(searchParams, key, entry, ancestors);
      }
    });
    return;
  }

  if (typeof value === "object") {
    if (ancestors.has(value))
      throw new TypeError(
        `Query parameter '${key}' contains a circular object.`,
      );
    ancestors.add(value);
    for (const [childKey, childValue] of Object.entries(value)) {
      appendQueryValue(
        searchParams,
        `${key}[${childKey}]`,
        childValue,
        ancestors,
      );
    }
    ancestors.delete(value);
    return;
  }

  if (
    typeof value !== "string" &&
    typeof value !== "number" &&
    typeof value !== "boolean"
  ) {
    throw new TypeError(
      `Query parameter '${key}' must contain only strings, finite numbers, booleans, arrays, objects, or nullish values.`,
    );
  }
  if (typeof value === "number" && !Number.isFinite(value)) {
    throw new TypeError(`Query parameter '${key}' must use a finite number.`);
  }
  searchParams.append(key, String(value));
}
