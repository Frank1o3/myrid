// @ts-check

import { createOwner } from "./owner.js";
import { effect } from "./effect.js";
import { insert } from "./insert.js";
import { removeNode } from "./dom.js";
import { signal } from "./signal.js";

/** @typedef {import("../types/index.d.ts").MyridChildren} MyridChildren */
/** @template T, K @typedef {{key: K, item: import("../types/index.d.ts").Signal<T>, index: import("../types/index.d.ts").Signal<number>, owner: import("./owner.js").OwnerScope, node: Node}} KeyedEntry<T, K> */

/** @param {{children?: MyridChildren}} props @returns {DocumentFragment} */
export function Fragment(props) {
  const fragment = document.createDocumentFragment();
  insert(fragment, () => props.children);
  return fragment;
}

/** @param {{target: Element | ShadowRoot, children?: MyridChildren}} props @returns {Comment} */
export function Portal(props) {
  if (
    !(props.target instanceof Element) &&
    !(props.target instanceof ShadowRoot)
  ) {
    throw new TypeError("Portal target must be an Element or ShadowRoot.");
  }
  const marker = document.createComment("myrid portal");
  createOwner((owner) => {
    const host = document.createElement("div");
    host.setAttribute("data-myrid-portal", "");
    host.style.display = "contents";
    props.target.appendChild(host);
    if (props.children !== undefined) insert(host, () => props.children);
    owner.onCleanup(() => removeNode(host));
  });
  return marker;
}

/**
 * Reconcile a reactive array by stable keys. Existing item owners and DOM nodes
 * are reused; item and index accessors update when their values change.
 *
 * @template T, K
 * @param {ParentNode} parent
 * @param {() => readonly T[]} getItems
 * @param {(item: T, index: number) => K} getKey
 * @param {(item: () => T, index: () => number) => Node} renderItem
 * @returns {() => void}
 */
export function keyed(parent, getItems, getKey, renderItem) {
  if (
    typeof getItems !== "function" ||
    typeof getKey !== "function" ||
    typeof renderItem !== "function"
  ) {
    throw new TypeError("keyed expects item, key, and render callbacks.");
  }
  const anchor = document.createComment("myrid keyed list");
  parent.appendChild(anchor);
  const root = createOwner((owner) => {
    owner.onCleanup(() => removeNode(anchor));
    /** @type {Map<K, KeyedEntry<T, K>>} */
    let entries = new Map();
    effect(() => {
      const items = getItems();
      /** @type {K[]} */
      const keys = [];
      const seen = new Set();
      items.forEach((item, index) => {
        const key = getKey(item, index);
        if (seen.has(key))
          throw new Error("Myrid keyed lists require unique keys.");
        seen.add(key);
        keys.push(key);
      });

      /** @type {Map<K, KeyedEntry<T, K>>} */
      const next = new Map();
      /** @type {KeyedEntry<T, K>[]} */
      const ordered = [];
      items.forEach((item, index) => {
        const key = /** @type {K} */ (keys[index]);
        let entry = entries.get(key);
        if (entry === undefined) {
          owner.run(() => {
            const itemValue = signal(item);
            const itemIndex = signal(index);
            /** @type {Node | undefined} */
            let node;
            const itemOwner = createOwner((scope) => {
              node = renderItem(
                () => itemValue.get(),
                () => itemIndex.get(),
              );
              if (!(node instanceof Node) || node instanceof DocumentFragment) {
                throw new TypeError(
                  "A keyed item renderer must return one DOM Node, not a DocumentFragment.",
                );
              }
              scope.onCleanup(() => removeNode(/** @type {Node} */ (node)));
            });
            entry = {
              key,
              item: itemValue,
              index: itemIndex,
              owner: itemOwner,
              node: /** @type {Node} */ (node),
            };
          });
          if (entry === undefined)
            throw new Error(
              "Myrid keyed item initialization did not complete.",
            );
        } else {
          entry.item.set(item);
          entry.index.set(index);
        }
        next.set(key, entry);
        ordered.push(entry);
      });

      for (const [key, entry] of entries) {
        if (!next.has(key)) entry.owner.dispose();
      }

      /** @type {Node} */
      let cursor = anchor;
      for (let index = ordered.length - 1; index >= 0; index -= 1) {
        const node = /** @type {{node: Node}} */ (ordered[index]).node;
        if (node.parentNode !== parent || node.nextSibling !== cursor)
          parent.insertBefore(node, cursor);
        cursor = node;
      }
      entries = next;
    });
  });
  return () => root.dispose();
}
