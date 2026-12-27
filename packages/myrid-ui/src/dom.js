// @ts-check

import { effect, insert, listen, setProp } from "@myrid/runtime";

/** @template {object} Props @param {string} tag @param {Props} [props] @param {import("@myrid/runtime").MyridChildren} [children] */
export function element(tag, props = /** @type {Props} */ ({}), children) {
  const node = document.createElement(tag);
  applyProps(node, props, new Set(["children"]));
  if (children !== undefined) insert(node, () => children);
  return node;
}

/** @template {object} Props @param {Element} node @param {Props} props @param {Set<string>} [skip] */
export function applyProps(node, props, skip = new Set()) {
  for (const [name, value] of Object.entries(props)) {
    if (skip.has(name) || value === undefined) continue;
    if (name.startsWith("on") && typeof value === "function") {
      listen(node, eventName(name), /** @type {EventListener} */ (value));
    } else if (typeof value === "function" && name !== "ref") {
      effect(() => setProp(node, name, /** @type {() => unknown} */ (value)()));
    } else {
      setProp(node, name, value);
    }
  }
}

/** @param {string} name */
function eventName(name) {
  return name.slice(2).toLowerCase();
}
