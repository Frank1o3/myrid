// @ts-check

import { pathWithinBase } from "./paths.js";

/** @param {MouseEvent} event @param {import("../types/index.d.ts").Router} router @param {{basePath: string, origin: string}} internals */
export function handleDocumentClick(event, router, internals) {
  if (
    event.defaultPrevented ||
    event.button !== 0 ||
    event.metaKey ||
    event.ctrlKey ||
    event.shiftKey ||
    event.altKey
  ) {
    return;
  }
  const target = event.target;
  if (!(target instanceof Element)) return;
  const anchor = target.closest("a[href]");
  if (
    !(anchor instanceof HTMLAnchorElement) ||
    anchor.hasAttribute("target") ||
    anchor.hasAttribute("download") ||
    anchor.relList.contains("external")
  ) {
    return;
  }
  const url = new URL(anchor.href, window.location.href);
  if (
    url.origin !== internals.origin ||
    pathWithinBase(url.pathname, internals.basePath) === null
  ) {
    return;
  }
  event.preventDefault();
  router.navigate(anchor.href, {
    replace: anchor.hasAttribute("data-myrid-replace"),
  });
}
