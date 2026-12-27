// @ts-check

import { removeNode } from "./dom.js";
import { createOwner } from "./owner.js";

/** @typedef {{dispose: () => void}} MountedApplication */

/** @template P @typedef {(props: P) => Node} Component */

/** @type {WeakMap<Element, MountedApplication>} */
const mountedTargets = new WeakMap();

/**
 * Capture a component's root nodes before insertion. A DocumentFragment is
 * emptied when inserted, so its children must be remembered for disposal.
 *
 * @param {Node} rendered
 * @returns {Node[]}
 */
function rootNodes(rendered) {
  return rendered instanceof DocumentFragment
    ? [...rendered.childNodes]
    : [rendered];
}

/**
 * Mount a component into a DOM target with an independent root owner scope.
 * Mounting again on the same target disposes the prior Myrid mount first.
 *
 * @template {Record<string, any>} P
 * @param {Component<P>} component
 * @param {Element | null} [target]
 * @param {P} [props]
 * @returns {MountedApplication}
 */
export function mount(
  component,
  target = document.querySelector("#app"),
  props,
) {
  if (typeof component !== "function") {
    throw new TypeError("Myrid component must be a function.");
  }
  if (target === null) {
    throw new Error("Myrid could not find the #app mount element.");
  }
  const previous = mountedTargets.get(target);
  if (previous !== undefined) {
    previous.dispose();
  }

  const owner = createOwner((scope) => {
    const rendered = component(props ?? /** @type {P} */ ({}));
    if (!(rendered instanceof Node)) {
      throw new TypeError("Myrid component must return a DOM Node.");
    }
    const nodes = rootNodes(rendered);
    target.replaceChildren(rendered);
    scope.onCleanup(() => {
      for (const node of nodes) removeNode(node);
    });
  });

  let disposed = false;
  /** @type {MountedApplication} */
  const application = Object.freeze({
    dispose() {
      if (disposed) return;
      disposed = true;
      try {
        owner.dispose();
      } finally {
        if (mountedTargets.get(target) === application) {
          mountedTargets.delete(target);
        }
      }
    },
  });
  mountedTargets.set(target, application);
  return application;
}

/**
 * Invoke a component inside its own child owner scope and return its DOM node.
 * Partial work created before a thrown error is disposed automatically.
 *
 * @template {Record<string, any>} P
 * @param {Component<P>} component
 * @param {P} [props]
 * @returns {Node}
 */
export function renderComponent(component, props) {
  if (typeof component !== "function") {
    throw new TypeError("Myrid component must be a function.");
  }
  /** @type {Node | undefined} */
  let root;
  createOwner((scope) => {
    const rendered = component(props ?? /** @type {P} */ ({}));
    if (!(rendered instanceof Node)) {
      throw new TypeError("Myrid component must return a DOM Node.");
    }
    if (
      !(rendered instanceof DocumentFragment) &&
      rendered.parentNode !== null
    ) {
      throw new TypeError("Myrid component must return a detached DOM Node.");
    }
    root = rendered;
    const nodes = rootNodes(rendered);
    scope.onCleanup(() => {
      for (const node of nodes) removeNode(node);
    });
  });
  return /** @type {Node} */ (root);
}
