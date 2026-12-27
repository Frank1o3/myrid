// @ts-check

import { insert } from "@myrid/runtime";

import { routerInternals } from "./internals.js";

/**
 * Build an accessible anchor with a real href. Client-side interception is handled by RouterView.
 *
 * @param {{router: import("../types/index.d.ts").Router, to: string, children?: import("@myrid/runtime").MyridChildren, id?: string, className?: string, target?: string, download?: boolean | string, rel?: string, ariaLabel?: string, replace?: boolean}} props
 * @returns {HTMLAnchorElement}
 */
export function Link(props) {
  if (routerInternals.get(props.router) === undefined) {
    throw new TypeError("Link expects a router created by createRouter.");
  }
  const anchor = document.createElement("a");
  anchor.href = props.router.href(props.to);
  if (props.id !== undefined) anchor.id = props.id;
  if (props.className !== undefined) anchor.className = props.className;
  if (props.target !== undefined) anchor.setAttribute("target", props.target);
  if (props.download !== undefined) {
    anchor.setAttribute(
      "download",
      props.download === true ? "" : String(props.download),
    );
  }
  if (props.rel !== undefined) anchor.rel = props.rel;
  if (props.ariaLabel !== undefined)
    anchor.setAttribute("aria-label", props.ariaLabel);
  if (props.replace === true) anchor.setAttribute("data-myrid-replace", "");
  insert(anchor, () => props.children);
  return anchor;
}
