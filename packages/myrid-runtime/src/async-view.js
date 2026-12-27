// @ts-check

import { insert } from "./insert.js";

/**
 * Render one resource into an independent DOM region. Pending and error states
 * replace only this region; successful stale data remains visible while a
 * resource refreshes.
 *
 * @template T
 * @param {{resource: import("../types/index.d.ts").Resource<T>, pending?: import("../types/index.d.ts").MyridChildren, children?: import("../types/index.d.ts").MyridChildren, render?: (data: T, state: import("../types/index.d.ts").ResourceState<T>) => import("../types/index.d.ts").MyridChildren, error?: (error: unknown, retry: () => void, data?: T) => import("../types/index.d.ts").MyridChildren, cancelled?: (reason: unknown, retry: () => void, data?: T) => import("../types/index.d.ts").MyridChildren, className?: string}} props
 * @returns {HTMLDivElement}
 */
export function ResourceBoundary(props) {
  if (
    props === null ||
    typeof props !== "object" ||
    props.resource === undefined
  ) {
    throw new TypeError("ResourceBoundary expects a resource.");
  }
  const host = document.createElement("div");
  host.setAttribute("data-myrid-resource", "");
  if (props.className !== undefined) host.className = props.className;

  insert(host, () => {
    const state = props.resource.state();
    if (state.status === "pending") {
      return props.pending ?? pendingFallback();
    }
    if (state.status === "success") {
      return props.render === undefined
        ? props.children
        : props.render(state.data, state);
    }
    if (state.status === "error") {
      return (
        props.error?.(state.error, props.resource.refetch, state.data) ??
        errorFallback()
      );
    }
    return (
      props.cancelled?.(state.reason, props.resource.refetch, state.data) ??
      cancelledFallback()
    );
  });
  return host;
}

function pendingFallback() {
  const node = document.createElement("span");
  node.setAttribute("role", "status");
  node.setAttribute("aria-busy", "true");
  node.textContent = "Loading";
  return node;
}

function errorFallback() {
  const node = document.createElement("span");
  node.setAttribute("role", "alert");
  node.textContent = "This content could not be loaded.";
  return node;
}

function cancelledFallback() {
  const node = document.createElement("span");
  node.setAttribute("role", "status");
  node.textContent = "Loading was cancelled.";
  return node;
}
