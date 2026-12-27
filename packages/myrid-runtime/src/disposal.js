// @ts-check

import {
  activeObserver,
  activeOwner,
  setActiveObserver,
  setActiveOwner,
} from "./context.js";
import { captureError, throwCaptured } from "./errors.js";

/** @typedef {import("./context.js").Cleanup} Cleanup */
/** @typedef {import("./context.js").EffectObserver} EffectObserver */
/** @typedef {import("./context.js").OwnerNode} OwnerNode */
/** @typedef {import("./context.js").OwnerScopeState} OwnerScopeState */

/** @param {EffectObserver} observer */
export function disposeObserver(observer) {
  if (observer.disposed) return;
  observer.disposed = true;
  observer.cancelScheduled?.();
  observer.cancelScheduled = undefined;
  observer.scheduled = false;
  /** @type {unknown[]} */
  const errors = [];

  disposeChildren(observer, errors);

  for (const dependency of observer.dependencies) dependency.delete(observer);
  observer.dependencies.clear();

  runCleanups(observer.cleanups, errors);

  observer.owner?.children.delete(observer);
  throwCaptured(errors, "One or more Myrid effect cleanups failed.");
}

/** @param {OwnerScopeState} owner */
export function disposeOwner(owner) {
  if (owner.disposed) return;
  owner.disposed = true;
  /** @type {unknown[]} */
  const errors = [];

  try {
    owner.abortController.abort();
  } catch (error) {
    errors.push(error);
  }

  disposeChildren(owner, errors);
  runCleanups(owner.cleanups, errors);
  owner.owner?.children.delete(owner);
  throwCaptured(errors, "One or more Myrid owner cleanups failed.");
}

/** @param {OwnerNode} owner @param {unknown[]} errors */
export function disposeChildren(owner, errors) {
  for (const child of [...owner.children].reverse()) {
    captureError(() => disposeNode(child), errors);
  }
  owner.children.clear();
}

/** @param {import("./context.js").OwnedNode} node */
function disposeNode(node) {
  if (node.kind === "effect") {
    disposeObserver(node);
  } else if (node.kind === "computed") {
    node.dispose();
  } else {
    disposeOwner(node);
  }
}

/** @param {Cleanup[]} cleanups @param {unknown[]} errors */
export function runCleanups(cleanups, errors) {
  for (const cleanup of cleanups.splice(0).reverse()) {
    captureError(() => runCleanup(cleanup), errors);
  }
}

/** @param {Cleanup} cleanup */
function runCleanup(cleanup) {
  const previousObserver = activeObserver;
  const previousOwner = activeOwner;
  setActiveObserver(null);
  setActiveOwner(null);
  try {
    cleanup();
  } finally {
    setActiveObserver(previousObserver);
    setActiveOwner(previousOwner);
  }
}
