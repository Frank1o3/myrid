// @ts-check

/** @typedef {() => void} Cleanup */

/** @typedef {OwnerScopeState | EffectObserver} OwnerNode */

/**
 * @typedef {object} OwnerScopeState
 * @property {"owner"} kind
 * @property {OwnerNode | null} owner
 * @property {Set<OwnerNode>} children
 * @property {Cleanup[]} cleanups
 * @property {AbortController} abortController
 * @property {boolean} disposed
 */

/**
 * @typedef {object} EffectObserver
 * @property {"effect"} kind
 * @property {() => void} callback
 * @property {Set<Set<EffectObserver>>} dependencies
 * @property {Cleanup[]} cleanups
 * @property {Set<OwnerNode>} children
 * @property {OwnerNode | null} owner
 * @property {boolean} running
 * @property {boolean} pending
 * @property {boolean} disposed
 * @property {() => void} run
 * @property {() => void} dispose
 */

/** @type {EffectObserver | null} */
export let activeObserver = null;

/** @type {OwnerNode | null} */
export let activeOwner = null;

/** @param {EffectObserver | null} observer */
export function setActiveObserver(observer) {
  activeObserver = observer;
}

/** @param {OwnerNode | null} owner */
export function setActiveOwner(owner) {
  activeOwner = owner;
}
