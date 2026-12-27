// @ts-check

/** @typedef {(parent: ParentNode) => void} ChildMount */

/** @typedef {Readonly<Record<symbol, ChildMount>>} ChildContent */

export const MYRID_CHILD = Symbol("myrid.child");

/**
 * Wrap a lazy child-rendering callback as opaque Myrid child content.
 *
 * @param {ChildMount} mountCallback
 * @returns {ChildContent}
 */
export function createChildren(mountCallback) {
  if (typeof mountCallback !== "function") {
    throw new TypeError("createChildren expects a mounting callback.");
  }
  return Object.freeze({ [MYRID_CHILD]: mountCallback });
}

/** @param {unknown} value @returns {value is ChildContent} */
export function isChildContent(value) {
  return (
    typeof value === "object" &&
    value !== null &&
    MYRID_CHILD in value &&
    typeof (/** @type {Record<symbol, unknown>} */ (value)[MYRID_CHILD]) ===
      "function"
  );
}
