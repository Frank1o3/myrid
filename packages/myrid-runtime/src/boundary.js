// @ts-check

import { setOwnerErrorHandler } from "./context.js";
import { createOwner } from "./owner.js";
import { insert } from "./insert.js";
import { removeNode } from "./dom.js";

/**
 * Contain render and effect errors for a local subtree. Calling the supplied
 * reset function disposes the fallback and remounts the child content.
 *
 * @param {{children?: import("../types/index.d.ts").MyridChildren, fallback?: Node | ((error: unknown, reset: () => void) => Node), onError?: (error: unknown) => void, className?: string}} props
 * @returns {HTMLDivElement}
 */
export function ErrorBoundary(props) {
  const host = document.createElement("div");
  host.setAttribute("data-myrid-error-boundary", "");
  if (props.className !== undefined) host.className = props.className;
  /** @type {import("./owner.js").OwnerScope | undefined} */
  let contentOwner;
  /** @type {import("./owner.js").OwnerScope | undefined} */
  let fallbackOwner;
  let failed = false;
  /** @type {import("./owner.js").OwnerScope} */
  let boundaryOwner;

  const reset = () => {
    if (!failed) return;
    failed = false;
    fallbackOwner?.dispose();
    fallbackOwner = undefined;
    contentOwner = undefined;
    host.replaceChildren();
    mountContent();
  };

  /** @param {unknown} error */
  const showFallback = (error) => {
    if (failed) throw error;
    failed = true;
    contentOwner?.dispose();
    contentOwner = undefined;
    boundaryOwner.run(() => {
      fallbackOwner = createOwner((scope) => {
        const node =
          typeof props.fallback === "function"
            ? props.fallback(error, reset)
            : (props.fallback ?? defaultFallback());
        if (!(node instanceof Node))
          throw new TypeError("ErrorBoundary fallback must return a DOM Node.");
        host.replaceChildren(node);
        scope.onCleanup(() => removeNode(node));
      });
    });
    props.onError?.(error);
  };

  boundaryOwner = createOwner(() => setOwnerErrorHandler(showFallback));
  mountContent();
  return host;

  function mountContent() {
    boundaryOwner.run(() => {
      contentOwner = createOwner(() => {
        if (props.children !== undefined) insert(host, () => props.children);
      });
    });
  }
}

function defaultFallback() {
  const message = document.createElement("p");
  message.setAttribute("role", "alert");
  message.textContent = "This part of the page could not be displayed.";
  return message;
}
