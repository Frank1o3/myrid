// @ts-check

/** @typedef {() => void} Cleanup */

/** @typedef {"adaptive" | "eager" | "progressive"} DeliveryMode */
/** @typedef {{effectiveType?: string, rtt?: number, downlink?: number, saveData?: boolean}} NetworkInformation */

/** @type {Set<string>} */
const preloadedResources = new Set();
/** @type {Map<string, Promise<void>>} */
const stylesheetLoads = new Map();

/**
 * @param {DeliveryMode} mode
 * @param {{online?: boolean, connection?: NetworkInformation}} [environment]
 */
export function shouldPreloadModules(mode, environment) {
  if (mode === "eager") return true;
  if (mode === "progressive") return false;
  const browserNavigator = /** @type {Navigator & {connection?: NetworkInformation}} */ (
    typeof navigator === "undefined" ? {} : navigator
  );
  const online = environment?.online ?? browserNavigator.onLine;
  const connection = environment?.connection ?? browserNavigator.connection;
  if (online === false || connection?.saveData === true || connection === undefined) return false;
  if (connection.effectiveType === "slow-2g" || connection.effectiveType === "2g") return false;
  if ((connection.rtt ?? 0) > 500 || (connection.downlink ?? 10) < 1.5) return false;
  return true;
}

/**
 * Schedule native browser preloads without evaluating application modules.
 * @param {readonly string[]} modules
 * @param {readonly string[]} stylesheets
 * @param {DeliveryMode} [mode]
 * @param {{online?: boolean, connection?: NetworkInformation}} [environment]
 */
export function scheduleModulePreloads(modules, stylesheets, mode = "adaptive", environment) {
  if (typeof document === "undefined" || !shouldPreloadModules(mode, environment)) return;
  const schedule = () => {
    for (const [href, relation] of [
      ...modules.map((href) => [href, "modulepreload"]),
      ...stylesheets.map((href) => [href, "style"]),
    ]) {
      if (preloadedResources.has(href)) continue;
      preloadedResources.add(href);
      const link = document.createElement("link");
      link.rel = relation === "style" ? "preload" : "modulepreload";
      if (relation === "style") link.as = "style";
      link.href = href;
      document.head.append(link);
    }
  };
  if (typeof requestIdleCallback === "function") requestIdleCallback(schedule, { timeout: 2000 });
  else setTimeout(schedule, 0);
}

/** @template T @param {readonly string[]} stylesheets @param {() => Promise<T>} loadModule @returns {Promise<T>} */
export function loadModuleWithStyles(stylesheets, loadModule) {
  const stylePromise = Promise.all(stylesheets.map(loadStylesheet));
  const modulePromise = loadModule();
  return Promise.all([stylePromise, modulePromise]).then(([, module]) => module);
}

/** @param {string} href @returns {Promise<void>} */
function loadStylesheet(href) {
  const existing = /** @type {HTMLLinkElement[]} */ ([...document.querySelectorAll('link[rel="stylesheet"]')])
    .find((link) => link.href === new URL(href, document.baseURI).href);
  if (existing?.sheet !== null && existing?.sheet !== undefined) return Promise.resolve();
  const cached = stylesheetLoads.get(href);
  if (cached !== undefined) return cached;
  const link = existing ?? document.createElement("link");
  const created = existing === undefined;
  if (created) {
    link.rel = "stylesheet";
    link.href = href;
  }
  /** @type {Promise<void>} */
  const load = new Promise((resolve, reject) => {
    link.addEventListener("load", () => resolve(), { once: true });
    link.addEventListener("error", () => reject(new Error(`Myrid could not load stylesheet '${href}'.`)), { once: true });
  });
  /** @type {Promise<void>} */
  let tracked;
  tracked = load.catch((error) => {
    if (stylesheetLoads.get(href) === tracked) stylesheetLoads.delete(href);
    if (created) link.remove();
    throw error;
  });
  stylesheetLoads.set(href, tracked);
  if (created) document.head.append(link);
  return tracked;
}

/** @typedef {OwnerScopeState | EffectObserver} OwnerNode */

/**
 * @typedef {object} OwnerScope
 * @property {(callback: () => void) => void} run
 * @property {(cleanup: Cleanup) => void} onCleanup
 * @property {(target: EventTarget, type: string, listener: EventListenerOrEventListenerObject, options?: AddEventListenerOptions) => void} listen
 * @property {() => void} dispose
 */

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

/** @template T @typedef {{get: () => T, set: (value: T) => void, update: (updater: (current: T) => T) => void}} Signal */

/** @typedef {(parent: ParentNode) => void} ChildMount */

/** @typedef {Readonly<Record<symbol, ChildMount>>} ChildContent */

/** @typedef {{dispose: () => void}} MountedApplication */

/** @template P @typedef {(props: P) => Node} Component */

const MAX_SYNCHRONOUS_EFFECT_RUNS = 100;
const MYRID_CHILD = Symbol("myrid.child");

/** @type {WeakMap<Element, MountedApplication>} */
const mountedTargets = new WeakMap();

/** @type {EffectObserver | null} */
let activeObserver = null;

/** @type {OwnerNode | null} */
let activeOwner = null;

/**
 * Create a signal with an explicit getter and setter.
 *
 * @template T
 * @param {T} initialValue
 * @returns {Signal<T>}
 */
export function signal(initialValue) {
  let value = initialValue;
  /** @type {Set<EffectObserver>} */
  const subscribers = new Set();

  const get = () => {
    if (activeObserver !== null && !activeObserver.disposed) {
      subscribers.add(activeObserver);
      activeObserver.dependencies.add(subscribers);
    }
    return value;
  };

  /** @param {T} nextValue */
  const set = (nextValue) => {
    if (Object.is(value, nextValue)) return;
    value = nextValue;

    /** @type {unknown[]} */
    const errors = [];
    for (const subscriber of [...subscribers]) {
      captureError(() => subscriber.run(), errors);
    }
    throwCaptured(errors, "One or more Myrid effects failed during a signal update.");
  };

  /** @param {(current: T) => T} updater */
  const update = (updater) => {
    if (typeof updater !== "function") {
      throw new TypeError("signal.update expects a function.");
    }
    set(updater(value));
  };

  return Object.freeze({ get, set, update });
}

/**
 * Create an owner scope and synchronously run its setup callback within it.
 * Nested scopes and effects created by the callback belong to the returned scope.
 *
 * Disposal aborts owned event listeners first, disposes children in reverse
 * creation order, then runs cleanup callbacks in reverse registration order.
 * All cleanup work is attempted even when an earlier cleanup throws.
 *
 * @param {(owner: OwnerScope) => void} callback
 * @returns {OwnerScope}
 */
export function createOwner(callback) {
  if (typeof callback !== "function") {
    throw new TypeError("createOwner expects a setup callback.");
  }
  if (activeOwner?.disposed) {
    throw new Error("Cannot create an owner inside a disposed owner.");
  }

  const parent = activeOwner;
  /** @type {OwnerScopeState} */
  const state = {
    kind: "owner",
    owner: parent,
    children: new Set(),
    cleanups: [],
    abortController: new AbortController(),
    disposed: false,
  };
  parent?.children.add(state);

  /** @type {OwnerScope} */
  const owner = Object.freeze({
    run(task) {
      assertOwnerActive(state);
      return runInOwner(state, task);
    },
    onCleanup(cleanup) {
      assertOwnerActive(state);
      validateCleanup(cleanup);
      state.cleanups.push(cleanup);
    },
    listen(target, type, listener, options) {
      assertOwnerActive(state);
      target.addEventListener(type, listener, {
        ...options,
        signal: state.abortController.signal,
      });
    },
    dispose() {
      disposeOwner(state);
    },
  });

  try {
    runInOwner(state, () => callback(owner));
  } catch (error) {
    try {
      disposeOwner(state);
    } catch (cleanupError) {
      throw new AggregateError(
        [error, cleanupError],
        "Myrid owner setup and cleanup both failed.",
      );
    }
    throw error;
  }

  return owner;
}

/**
 * Run a callback immediately and track the signals it reads.
 *
 * Effects created during an effect callback belong to that effect. Effects
 * created in an owner setup or `run` callback belong to that owner instead.
 * Child effects and cleanup callbacks are released before each rerun.
 *
 * @param {() => void} callback
 * @returns {() => void} A disposer for this effect.
 */
export function effect(callback) {
  if (typeof callback !== "function") {
    throw new TypeError("effect expects a function.");
  }
  if (activeOwner?.disposed) {
    throw new Error("Cannot create an effect inside a disposed owner.");
  }

  const owner = activeOwner;
  /** @type {EffectObserver} */
  const observer = {
    kind: "effect",
    callback,
    dependencies: new Set(),
    cleanups: [],
    children: new Set(),
    owner,
    running: false,
    pending: false,
    disposed: false,
    run: () => runObserver(observer),
    dispose: () => disposeObserver(observer),
  };
  owner?.children.add(observer);

  try {
    observer.run();
  } catch (error) {
    try {
      observer.dispose();
    } catch (cleanupError) {
      throw new AggregateError(
        [error, cleanupError],
        "The initial Myrid effect and its cleanup both failed.",
      );
    }
    throw error;
  }

  return () => observer.dispose();
}

/**
 * Register cleanup for the currently running effect or owner callback.
 *
 * @param {Cleanup} cleanup
 */
export function onCleanup(cleanup) {
  validateCleanup(cleanup);
  if (activeOwner === null || activeOwner.disposed) {
    throw new Error("onCleanup must be called while a Myrid owner or effect is running.");
  }
  activeOwner.cleanups.push(cleanup);
}

/**
 * Wrap a lazy child-rendering callback as opaque Myrid child content.
 *
 * @param {ChildMount} mountCallback
 * @returns {ChildContent}
 */
export function createChildren(mountCallback) {
  if (typeof mountCallback !== "function") {
    throw new TypeError("createChildren expects a mounting callback.");
  }
  return Object.freeze({ [MYRID_CHILD]: mountCallback });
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
export function mount(component, target = document.querySelector("#app"), props) {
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

  /** @type {Node | undefined} */
  let root;
  const owner = createOwner((scope) => {
    const rendered = component(props ?? /** @type {P} */ ({}));
    if (!(rendered instanceof Node)) {
      throw new TypeError("Myrid component must return a DOM Node.");
    }
    root = rendered;
    target.replaceChildren(root);
    scope.onCleanup(() => removeNode(rendered));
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
    root = rendered;
    scope.onCleanup(() => removeNode(rendered));
  });
  return /** @type {Node} */ (root);
}

/**
 * Attach an event listener owned by the active component owner or effect.
 * Nullish listeners are ignored so optional handler props work safely.
 *
 * @param {EventTarget} target
 * @param {string} type
 * @param {EventListenerOrEventListenerObject | null | undefined} listener
 * @param {AddEventListenerOptions} [options]
 */
export function listen(target, type, listener, options) {
  if (listener === null || listener === undefined) return;
  if (
    typeof listener !== "function" &&
    (typeof listener !== "object" || typeof listener.handleEvent !== "function")
  ) {
    throw new TypeError("Myrid event listener must be a function or EventListenerObject.");
  }
  if (activeOwner === null || activeOwner.disposed) {
    throw new Error("Myrid event listeners must be registered inside an active owner or effect.");
  }
  if (activeOwner.kind === "owner") {
    target.addEventListener(type, listener, {
      ...options,
      signal: activeOwner.abortController.signal,
    });
    return;
  }
  const controller = new AbortController();
  target.addEventListener(type, listener, {
    ...options,
    signal: controller.signal,
  });
  activeOwner.cleanups.push(() => controller.abort());
}

/**
 * Update a DOM property or attribute directly without rebuilding the element.
 *
 * @param {Element} element
 * @param {string} name
 * @param {unknown} value
 */
export function setProp(element, name, value) {
  if (name === "value") {
    const next = value === null || value === undefined ? "" : String(value);
    const control = /** @type {HTMLInputElement} */ (element);
    if (control.value !== next) {
      control.value = next;
    }
    return;
  }
  if (name === "checked") {
    /** @type {HTMLInputElement} */ (element).checked = Boolean(value);
    return;
  }
  if (
    name === "disabled" ||
    name === "hidden" ||
    name === "required" ||
    name === "multiple" ||
    name === "selected" ||
    name === "readOnly"
  ) {
    const enabled = Boolean(value);
    const attributeName = name === "readOnly" ? "readonly" : name;
    if (name in element) {
      /** @type {Record<string, unknown>} */ (/** @type {unknown} */ (element))[name] = enabled;
    }
    if (enabled) {
      element.setAttribute(attributeName, "");
    } else {
      element.removeAttribute(attributeName);
    }
    return;
  }
  if (value === null || value === undefined || value === false) {
    element.removeAttribute(name);
    return;
  }
  if (value === true) {
    element.setAttribute(name, "");
    return;
  }
  element.setAttribute(name, String(value));
}

/**
 * Insert a reactive expression, DOM node, or lazy child content into a parent
 * node using one persistent text marker node.
 *
 * @param {ParentNode} parent
 * @param {() => unknown} getter
 */
export function insert(parent, getter) {
  if (typeof getter !== "function") {
    throw new TypeError("insert expects a getter function.");
  }
  const marker = document.createTextNode("");
  parent.appendChild(marker);

  /** @type {Node[]} */
  let mountedNodes = [];
  /** @type {OwnerScope[]} */
  let childOwners = [];

  const clearMounted = () => {
    /** @type {unknown[]} */
    const errors = [];
    if (childOwners.length > 0) {
      const owners = childOwners;
      childOwners = [];
      for (const owner of owners.reverse()) {
        captureError(() => owner.dispose(), errors);
      }
    }
    if (mountedNodes.length > 0) {
      const nodes = mountedNodes;
      mountedNodes = [];
      for (const node of nodes) {
        captureError(() => removeNode(node), errors);
      }
    }
    throwCaptured(errors, "One or more Myrid child cleanups failed.");
  };

  effect(() => {
    onCleanup(clearMounted);
    const value = getter();
    if (isChildContent(value)) {
      if (marker.data !== "") marker.data = "";
      const fragment = document.createDocumentFragment();
      childOwners.push(
        createOwner(() => {
          value[MYRID_CHILD](fragment);
        }),
      );
      mountedNodes = [...fragment.childNodes];
      marker.parentNode?.insertBefore(fragment, marker);
      return;
    }
    if (value instanceof Node) {
      if (marker.data !== "") marker.data = "";
      mountedNodes =
        value instanceof DocumentFragment ? [...value.childNodes] : [value];
      marker.parentNode?.insertBefore(value, marker);
      return;
    }
    if (Array.isArray(value)) {
      if (marker.data !== "") marker.data = "";
      const fragment = document.createDocumentFragment();
      mountArrayInto(value, fragment, childOwners);
      mountedNodes = [...fragment.childNodes];
      marker.parentNode?.insertBefore(fragment, marker);
      return;
    }
    const next =
      value === null || value === undefined || typeof value === "boolean"
        ? ""
        : String(value);
    if (marker.data !== next) {
      marker.data = next;
    }
  });
}

/**
 * Recursively append array child items (matching `MyridChildren`) into a fragment.
 *
 * @param {readonly unknown[]} items
 * @param {DocumentFragment} fragment
 * @param {OwnerScope[]} childOwners
 */
function mountArrayInto(items, fragment, childOwners) {
  for (const item of items) {
    if (item === null || item === undefined || typeof item === "boolean") {
      continue;
    }
    if (Array.isArray(item)) {
      mountArrayInto(item, fragment, childOwners);
      continue;
    }
    if (isChildContent(item)) {
      childOwners.push(
        createOwner(() => {
          item[MYRID_CHILD](fragment);
        }),
      );
      continue;
    }
    if (item instanceof Node) {
      fragment.appendChild(item);
      continue;
    }
    fragment.appendChild(document.createTextNode(String(item)));
  }
}

/** @param {unknown} value @returns {value is ChildContent} */
function isChildContent(value) {
  return (
    typeof value === "object" &&
    value !== null &&
    MYRID_CHILD in value &&
    typeof /** @type {Record<symbol, unknown>} */ (value)[MYRID_CHILD] === "function"
  );
}

/** @param {Node} node */
function removeNode(node) {
  node.parentNode?.removeChild(node);
}

/** @param {OwnerScopeState} owner */
function assertOwnerActive(owner) {
  if (owner.disposed) {
    throw new Error("Cannot use a disposed Myrid owner.");
  }
}

/** @param {unknown} cleanup */
function validateCleanup(cleanup) {
  if (typeof cleanup !== "function") {
    throw new TypeError("cleanup registration expects a function.");
  }
}

/** @param {OwnerScopeState} owner @param {() => void} callback */
function runInOwner(owner, callback) {
  const previousOwner = activeOwner;
  const previousObserver = activeObserver;
  activeOwner = owner;
  activeObserver = null;
  try {
    callback();
  } finally {
    activeOwner = previousOwner;
    activeObserver = previousObserver;
  }
}

/** @param {EffectObserver} observer */
function runObserver(observer) {
  if (observer.disposed) return;
  if (observer.running) {
    observer.pending = true;
    return;
  }

  observer.running = true;
  /** @type {unknown[]} */
  const errors = [];
  let runs = 0;
  try {
    do {
      if (runs >= MAX_SYNCHRONOUS_EFFECT_RUNS) {
        errors.push(
          new Error(`An effect exceeded ${MAX_SYNCHRONOUS_EFFECT_RUNS} synchronous reruns.`),
        );
        break;
      }
      runs += 1;
      observer.pending = false;

      for (const dependency of observer.dependencies) dependency.delete(observer);
      observer.dependencies.clear();

      disposeChildren(observer, errors);
      runCleanups(observer.cleanups, errors);

      if (observer.disposed || errors.length > 0) break;

      const previousObserver = activeObserver;
      const previousOwner = activeOwner;
      activeObserver = observer;
      activeOwner = observer;
      try {
        observer.callback();
      } catch (error) {
        errors.push(error);
      } finally {
        activeObserver = previousObserver;
        activeOwner = previousOwner;
      }
      if (errors.length > 0) break;
    } while (observer.pending && !observer.disposed);
  } finally {
    observer.running = false;
  }

  throwCaptured(errors, "A Myrid effect failed.");
}

/** @param {EffectObserver} observer */
function disposeObserver(observer) {
  if (observer.disposed) return;
  observer.disposed = true;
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
function disposeOwner(owner) {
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
function disposeChildren(owner, errors) {
  for (const child of [...owner.children].reverse()) {
    captureError(() => disposeNode(child), errors);
  }
  owner.children.clear();
}

/** @param {OwnerNode} node */
function disposeNode(node) {
  if (node.kind === "effect") {
    disposeObserver(node);
  } else {
    disposeOwner(node);
  }
}

/** @param {Cleanup[]} cleanups @param {unknown[]} errors */
function runCleanups(cleanups, errors) {
  for (const cleanup of cleanups.splice(0).reverse()) {
    captureError(() => runCleanup(cleanup), errors);
  }
}

/** @param {Cleanup} cleanup */
function runCleanup(cleanup) {
  const previousObserver = activeObserver;
  const previousOwner = activeOwner;
  activeObserver = null;
  activeOwner = null;
  try {
    cleanup();
  } finally {
    activeObserver = previousObserver;
    activeOwner = previousOwner;
  }
}

/** @param {() => void} callback @param {unknown[]} errors */
function captureError(callback, errors) {
  try {
    callback();
  } catch (error) {
    errors.push(error);
  }
}

/** @param {unknown[]} errors @param {string} message */
function throwCaptured(errors, message) {
  if (errors.length === 1) throw errors[0];
  if (errors.length > 1) throw new AggregateError(errors, message);
}
