// @ts-check

import { isChildContent, MYRID_CHILD } from "./children.js";
import { removeNode } from "./dom.js";
import { effect } from "./effect.js";
import { captureError, throwCaptured } from "./errors.js";
import { createOwner, onCleanup } from "./owner.js";

/** @typedef {import("./owner.js").OwnerScope} OwnerScope */

/**
 * Insert a reactive expression, DOM node, or lazy child content into a parent
 * node using one persistent text marker node.
 *
 * @param {ParentNode} parent
 * @param {() => unknown} getter
 */
export function insert(parent, getter) {
  if (typeof getter !== "function") {
    throw new TypeError("insert expects a getter function.");
  }
  const marker = document.createTextNode("");
  parent.appendChild(marker);

  /** @type {Node[]} */
  let mountedNodes = [];
  /** @type {OwnerScope[]} */
  let childOwners = [];

  const clearMounted = () => {
    /** @type {unknown[]} */
    const errors = [];
    if (childOwners.length > 0) {
      const owners = childOwners;
      childOwners = [];
      for (const owner of owners.reverse()) {
        captureError(() => owner.dispose(), errors);
      }
    }
    if (mountedNodes.length > 0) {
      const nodes = mountedNodes;
      mountedNodes = [];
      for (const node of nodes) {
        captureError(() => removeNode(node), errors);
      }
    }
    throwCaptured(errors, "One or more Myrid child cleanups failed.");
  };

  effect(() => {
    onCleanup(clearMounted);
    const value = getter();
    if (isChildContent(value)) {
      if (marker.data !== "") marker.data = "";
      const fragment = document.createDocumentFragment();
      childOwners.push(
        createOwner(() => {
          value[MYRID_CHILD](fragment);
        }),
      );
      mountedNodes = [...fragment.childNodes];
      marker.parentNode?.insertBefore(fragment, marker);
      return;
    }
    if (value instanceof Node) {
      if (marker.data !== "") marker.data = "";
      mountedNodes =
        value instanceof DocumentFragment ? [...value.childNodes] : [value];
      marker.parentNode?.insertBefore(value, marker);
      return;
    }
    if (Array.isArray(value)) {
      if (marker.data !== "") marker.data = "";
      const fragment = document.createDocumentFragment();
      mountArrayInto(value, fragment, childOwners);
      mountedNodes = [...fragment.childNodes];
      marker.parentNode?.insertBefore(fragment, marker);
      return;
    }
    const next =
      value === null || value === undefined || typeof value === "boolean"
        ? ""
        : String(value);
    if (marker.data !== next) {
      marker.data = next;
    }
  });
}

/**
 * Recursively append array child items (matching `MyridChildren`) into a fragment.
 *
 * @param {readonly unknown[]} items
 * @param {DocumentFragment} fragment
 * @param {OwnerScope[]} childOwners
 */
function mountArrayInto(items, fragment, childOwners) {
  for (const item of items) {
    if (item === null || item === undefined || typeof item === "boolean") {
      continue;
    }
    if (Array.isArray(item)) {
      mountArrayInto(item, fragment, childOwners);
      continue;
    }
    if (isChildContent(item)) {
      childOwners.push(
        createOwner(() => {
          item[MYRID_CHILD](fragment);
        }),
      );
      continue;
    }
    if (item instanceof Node) {
      fragment.appendChild(item);
      continue;
    }
    fragment.appendChild(document.createTextNode(String(item)));
  }
}
