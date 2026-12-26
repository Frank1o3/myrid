// @ts-check

/** @param {Node} node */
export function removeNode(node) {
  node.parentNode?.removeChild(node);
}
