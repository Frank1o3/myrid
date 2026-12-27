// @ts-check

/** @typedef {() => void} Cleanup */

/** @typedef {OwnerScopeState | EffectObserver} OwnerNode */
/** @typedef {OwnerScopeState | EffectObserver | ComputedObserver} OwnedNode */

/**
 * @typedef {object} OwnerScopeState
 * @property {"owner"} kind
 * @property {OwnerNode | null} owner
 * @property {Set<OwnedNode>} children
 * @property {Cleanup[]} cleanups
 * @property {AbortController} abortController
 * @property {Map<symbol, unknown>} contexts
 * @property {((error: unknown) => void) | undefined} errorHandler
 * @property {boolean} disposed
 */

/**
 * @typedef {object} EffectObserver
 * @property {"effect"} kind
 * @property {() => void} callback
 * @property {Set<Set<Observer>>} dependencies
 * @property {Cleanup[]} cleanups
 * @property {Set<OwnedNode>} children
 * @property {OwnerNode | null} owner
 * @property {boolean} running
 * @property {boolean} pending
 * @property {boolean} scheduled
 * @property {(() => void) | undefined} cancelScheduled
 * @property {boolean} disposed
 * @property {() => void} run
 * @property {() => void} schedule
 * @property {() => void} dispose
 */
/**
 * @typedef {object} ComputedObserver
 * @property {"computed"} kind
 * @property {Set<Set<Observer>>} dependencies
 * @property {Set<Observer>} subscribers
 * @property {OwnerNode | null} owner
 * @property {boolean} dirty
 * @property {boolean} running
 * @property {boolean} disposed
 * @property {() => void} run
 * @property {() => void} invalidate
 * @property {() => void} dispose
 */

/** @typedef {EffectObserver | ComputedObserver} Observer */

/** @type {Observer | null} */
export let activeObserver = null;

/** @type {OwnerNode | null} */
export let activeOwner = null;

/** @param {Observer | null} observer */
export function setActiveObserver(observer) {
  activeObserver = observer;
}

/** @param {OwnerNode | null} owner */
export function setActiveOwner(owner) {
  activeOwner = owner;
}

/** @param {(error: unknown) => void} handler */
export function setOwnerErrorHandler(handler) {
  if (
    activeOwner === null ||
    activeOwner.kind !== "owner" ||
    activeOwner.disposed
  ) {
    throw new Error(
      "Error handlers must be registered inside an active owner scope.",
    );
  }
  activeOwner.errorHandler = handler;
}
