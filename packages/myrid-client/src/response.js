// @ts-check

/** @typedef {import("../types/response.d.ts").ResponseFormat} ResponseFormat */

const RESPONSE_FORMATS = new Set([
  "auto",
  "json",
  "text",
  "blob",
  "arrayBuffer",
  "formData",
  "response",
]);

/**
 * Validate the requested response format.
 *
 * @param {unknown} format
 */
export function assertResponseFormat(format) {
  if (
    typeof format !== "string" ||
    !RESPONSE_FORMATS.has(format)
  ) {
    throw new TypeError(
      `Unsupported response format '${String(format)}'.`,
    );
  }
}

/**
 * Parse a native Fetch response.
 *
 * Parse failures are returned separately rather than silently discarded.
 *
 * @param {Response} response
 * @param {ResponseFormat} responseType
 * @returns {Promise<{data: unknown, parseError?: unknown}>}
 */
export async function readResponse(response, responseType) {
  assertResponseFormat(responseType);

  if (responseType === "response") {
    return { data: response };
  }

  if (
    response.status === 204 ||
    response.status === 205 ||
    response.body === null
  ) {
    return { data: null };
  }

  try {
    switch (responseType) {
      case "json":
        return await readJSON(response);

      case "text":
        return { data: await response.text() };

      case "blob":
        return { data: await response.blob() };

      case "arrayBuffer":
        return { data: await response.arrayBuffer() };

      case "formData":
        return { data: await response.formData() };

      case "auto":
        return await readAutomatically(response);

      default:
        return {
          data: undefined,
          parseError: new TypeError(
            `Unsupported response format '${responseType}'.`,
          ),
        };
    }
  } catch (parseError) {
    return {
      data: undefined,
      parseError,
    };
  }
}

/**
 * Parse JSON regardless of the response Content-Type.
 *
 * Empty response bodies are represented as null.
 *
 * @param {Response} response
 * @returns {Promise<{data: unknown, parseError?: unknown}>}
 */
async function readJSON(response) {
  const text = await response.text();

  if (text.length === 0) {
    return { data: null };
  }

  return parseJSONText(text);
}

/**
 * Use Content-Type to choose between JSON and text.
 *
 * @param {Response} response
 * @returns {Promise<{data: unknown, parseError?: unknown}>}
 */
async function readAutomatically(response) {
  const text = await response.text();

  if (text.length === 0) {
    return { data: null };
  }

  const contentType = response.headers.get("content-type");

  if (!isJSONContentType(contentType)) {
    return { data: text };
  }

  return parseJSONText(text);
}

/**
 * Parse a JSON string while retaining the original text on failure.
 *
 * @param {string} text
 * @returns {{data: unknown, parseError?: unknown}}
 */
function parseJSONText(text) {
  try {
    return {
      data: JSON.parse(text),
    };
  } catch (parseError) {
    return {
      data: text,
      parseError,
    };
  }
}

/**
 * Identify JSON media types.
 *
 * Supports application/json, text/json, and structured +json types.
 *
 * @param {string | null} contentType
 * @returns {boolean}
 */
function isJSONContentType(contentType) {
  if (contentType === null) {
    return false;
  }

  const mediaType = contentType
    .split(";", 1)[0]
    .trim()
    .toLowerCase();

  return (
    mediaType === "application/json" ||
    mediaType === "text/json" ||
    mediaType.endsWith("+json")
  );
}

/**
 * Create a stable response wrapper.
 *
 * The native Response is retained as `raw`. For parsed response formats,
 * its body will already have been consumed.
 *
 * @param {Response} response
 * @param {unknown} data
 * @returns {import("../types/response.d.ts").ClientResponse<unknown>}
 */
export function createClientResponse(response, data) {
  return Object.freeze({
    data,
    status: response.status,
    statusText: response.statusText,
    ok: response.ok,
    url: response.url,
    redirected: response.redirected,
    type: response.type,
    headers: new Headers(response.headers),
    raw: response,
  });
}
