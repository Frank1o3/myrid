// @ts-check

/**
 * Merge headers in order. Later values replace earlier values
 * case-insensitively.
 *
 * @param {...(HeadersInit | undefined)} sources
 * @returns {Headers}
 */
export function mergeHeaders(...sources) {
  const result = new Headers();

  for (const source of sources) {
    if (source === undefined) {
      continue;
    }

    const incoming = new Headers(source);

    incoming.forEach((value, name) => {
      result.set(name, value);
    });
  }

  return result;
}

/**
 * Prepare a request body for native fetch.
 *
 * Native BodyInit values are passed through. Other JSON-compatible values
 * are serialized and receive an application/json Content-Type when none
 * has already been provided.
 *
 * @param {unknown} body
 * @param {Headers} headers
 * @returns {BodyInit | null | undefined}
 */
export function serializeBody(body, headers) {
  if (body === undefined || body === null) {
    return body;
  }

  if (isNativeBody(body)) {
    return /** @type {BodyInit} */ (body);
  }

  if (
    typeof body !== "object" &&
    typeof body !== "number" &&
    typeof body !== "boolean"
  ) {
    throw new TypeError(
      "Request body must be a native BodyInit value or a JSON-serializable value.",
    );
  }

  /** @type {string | undefined} */
  let serialized;

  try {
    serialized = JSON.stringify(body);
  } catch (cause) {
    throw new TypeError(
      "Request body could not be serialized as JSON.",
      { cause },
    );
  }

  if (serialized === undefined) {
    throw new TypeError(
      "Request body did not produce a JSON value.",
    );
  }

  if (!headers.has("content-type")) {
    headers.set("Content-Type", "application/json");
  }

  return serialized;
}

/**
 * Check whether a value is a native Fetch BodyInit value.
 *
 * @param {unknown} value
 * @returns {boolean}
 */
function isNativeBody(value) {
  if (typeof value === "string") {
    return true;
  }

  if (typeof Blob !== "undefined" && value instanceof Blob) {
    return true;
  }

  if (typeof FormData !== "undefined" && value instanceof FormData) {
    return true;
  }

  if (
    typeof URLSearchParams !== "undefined" &&
    value instanceof URLSearchParams
  ) {
    return true;
  }

  if (value instanceof ArrayBuffer || ArrayBuffer.isView(value)) {
    return true;
  }

  if (
    typeof ReadableStream !== "undefined" &&
    value instanceof ReadableStream
  ) {
    return true;
  }

  return false;
}
