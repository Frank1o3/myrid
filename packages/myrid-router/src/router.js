// @ts-check

import { routerInternals } from "./internals.js";
import { compileRoutes, matchCompiled, routeFor } from "./matching.js";
import { normalizeBasePath, pathWithinBase, resolveTarget } from "./paths.js";
import { commitTransitions, rollbackTransitions } from "./transitions.js";

/** @typedef {import("./internals.js").RouteComponent} RouteComponent */
/** @typedef {import("./internals.js").CompiledRoute} CompiledRoute */
/** @typedef {import("./internals.js").ViewTransition} ViewTransition */
/** @typedef {import("./internals.js").ViewPreparer} ViewPreparer */
/** @typedef {import("./internals.js").PreparedViews} PreparedViews */
/** @typedef {import("./internals.js").RouterInternal} RouterInternal */
/** @typedef {import("../types/index.d.ts").RouteLocation} RouteLocation */
/** @typedef {import("../types/index.d.ts").RouteDefinition} RouteDefinition */
/** @typedef {import("../types/index.d.ts").RouterOptions} RouterOptions */
/** @typedef {import("../types/index.d.ts").NavigationSnapshot} NavigationSnapshot */

/** @param {unknown} value @param {AbortSignal} signal @returns {Promise<unknown>} */
function abortable(value, signal) {
  if (signal.aborted) return Promise.reject(abortError());
  return new Promise((resolve, reject) => {
    const onAbort = () => reject(abortError());
    signal.addEventListener("abort", onAbort, { once: true });
    Promise.resolve(value).then(
      (result) => {
        signal.removeEventListener("abort", onAbort);
        resolve(result);
      },
      (error) => {
        signal.removeEventListener("abort", onAbort);
        reject(error);
      },
    );
  });
}

function abortError() {
  return new DOMException("Navigation was cancelled.", "AbortError");
}

/**
 * Compile nested routes and create a native History API controller.
 *
 * @param {readonly RouteDefinition[]} definitions
 * @param {RouterOptions} [options]
 * @returns {import("../types/index.d.ts").Router}
 */
export function createRouter(definitions, options = {}) {
  if (typeof window === "undefined") {
    throw new Error("createRouter must run in a browser window.");
  }
  if (
    options.notFound !== undefined &&
    typeof options.notFound !== "function"
  ) {
    throw new TypeError("Router notFound must be a component function.");
  }
  if (options.onError !== undefined && typeof options.onError !== "function") {
    throw new TypeError("Router onError must be a function.");
  }
  if (
    options.beforeNavigate !== undefined &&
    typeof options.beforeNavigate !== "function"
  ) {
    throw new TypeError("Router beforeNavigate must be a function.");
  }
  const routes = compileRoutes(definitions);
  const basePath = normalizeBasePath(options.basePath ?? "/");
  const origin = window.location.origin;
  let current = matchCompiled(routes, new URL(window.location.href), basePath);
  /** @type {Set<ViewPreparer>} */
  const views = new Set();
  /** @type {Map<string, RouteComponent>} */
  const loaded = new Map();
  /** @type {Map<string, Promise<RouteComponent>>} */
  const pending = new Map();
  const initialization = { done: false };
  /** @type {RouterInternal["navigationState"]} */
  const navigationState = {
    value: 0,
    pending: false,
    listeners: new Set(),
  };

  /** @param {NavigationSnapshot} snapshot */
  const notifyNavigation = (snapshot) => {
    for (const listener of [...navigationState.listeners]) {
      try {
        listener(snapshot);
      } catch (error) {
        reportError(error, snapshot.to);
      }
    }
  };

  /** @param {boolean} pendingNavigation @param {RouteLocation} from @param {RouteLocation} to */
  const setNavigationState = (pendingNavigation, from, to) => {
    navigationState.pending = pendingNavigation;
    notifyNavigation(Object.freeze({
      pending: pendingNavigation,
      from,
      to,
    }));
  };

  const cancelActiveNavigation = () => {
    if (navigationState.controller === undefined) return;
    navigationState.controller.abort();
    navigationState.controller = undefined;
    navigationState.value += 1;
    if (navigationState.pending) {
      setNavigationState(
        false,
        navigationState.from ?? current,
        navigationState.to ?? current,
      );
    }
  };

  /** @param {CompiledRoute} route @returns {Promise<RouteComponent>} */
  const loadRouteComponent = (route) => {
    const cached = loaded.get(route.path);
    if (cached !== undefined) return Promise.resolve(cached);
    const inFlight = pending.get(route.path);
    if (inFlight !== undefined) return inFlight;
    const loader = route.load;
    if (loader === undefined) {
      return Promise.reject(
        new TypeError(`Route '${route.path}' does not have a loader.`),
      );
    }
    const loading = Promise.resolve()
      .then(() => loader())
      .then((component) => {
        if (typeof component !== "function") {
          throw new TypeError(
            `Route loader for '${route.path}' must resolve to a component function.`,
          );
        }
        loaded.set(route.path, component);
        return component;
      });
    /** @type {Promise<RouteComponent>} */
    let tracked;
    tracked = loading.finally(() => {
      if (pending.get(route.path) === tracked) pending.delete(route.path);
    });
    pending.set(route.path, tracked);
    return tracked;
  };

  /** @param {unknown} error @param {RouteLocation} [location] */
  const reportError = (error, location = current) => {
    if (options.onError === undefined) {
      console.error("Myrid router navigation failed.", error);
      return;
    }
    try {
      options.onError(error, location);
    } catch (handlerError) {
      console.error("Myrid router error handler failed.", handlerError);
    }
  };

  /** @param {RouteLocation} candidate @returns {PreparedViews | false} */
  const prepareViews = (candidate) => {
    const previous = current;
    current = candidate;
    /** @type {ViewTransition[]} */
    const transitions = [];
    for (const prepare of views) {
      /** @type {ViewTransition | false} */
      let transition;
      try {
        transition = prepare(candidate);
      } catch (error) {
        transition = false;
        reportError(error, candidate);
      }
      if (transition === false) {
        current = previous;
        for (const staged of transitions.reverse()) {
          try {
            staged.rollback();
          } catch (error) {
            reportError(error, previous);
          }
        }
        return false;
      }
      transitions.push(transition);
    }
    return { previous, transitions };
  };

  /** @param {RouteLocation} candidate @param {RouteLocation} from @param {AbortSignal} signal @returns {Promise<RouteLocation | false>} */
  const resolveLocation = async (candidate, from, signal) => {
    if (signal.aborted) return false;
    if (options.beforeNavigate !== undefined) {
      const allowed = await abortable(
        options.beforeNavigate(candidate, from, signal),
        signal,
      );
      if (allowed === false || signal.aborted) return false;
    }
    const route = routeFor(routes, candidate);
    if (route === undefined) return candidate;
    for (const guard of route.guards) {
      const allowed = await abortable(guard(candidate, signal), signal);
      if (allowed === false || signal.aborted) return false;
    }
    const tasks = [];
    if (route.load !== undefined) {
      tasks.push(abortable(loadRouteComponent(route), signal));
    }
    for (const loader of route.dataLoaders) {
      tasks.push(abortable(loader.load(candidate, signal), signal));
    }
    const results = await Promise.all(tasks);
    if (signal.aborted) return false;
    /** @type {Record<string, unknown>} */
    const data = Object.create(null);
    const offset = route.load === undefined ? 0 : 1;
    route.dataLoaders.forEach((loader, index) => {
      data[loader.path] = results[offset + index];
    });
    return route.dataLoaders.length === 0
      ? candidate
      : Object.freeze({ ...candidate, data: Object.freeze(data) });
  };

  /** @param {RouteLocation} location */
  const locationRequiresAsync = (location) => {
    const route = routeFor(routes, location);
    return (
      options.beforeNavigate !== undefined ||
      (route !== undefined &&
        (route.load !== undefined ||
          route.guards.length > 0 ||
          route.dataLoaders.length > 0))
    );
  };

  /** @param {RouteLocation} candidate @param {URL} target @param {boolean} replace */
  const commitNavigation = (candidate, target, replace) => {
    const prepared = prepareViews(candidate);
    if (prepared === false) return false;
    try {
      if (replace)
        window.history.replaceState(window.history.state, "", target.href);
      else window.history.pushState(window.history.state, "", target.href);
    } catch (error) {
      current = prepared.previous;
      rollbackTransitions(prepared.transitions, reportError, prepared.previous);
      reportError(error, prepared.previous);
      return false;
    }
    commitTransitions(prepared.transitions, reportError, candidate);
    initialization.done = true;
    return true;
  };

  /** @param {RouteLocation} candidate @param {RouteLocation} from @returns {{request: number, controller: AbortController}} */
  const beginAsyncNavigation = (candidate, from) => {
    if (navigationState.controller !== undefined) {
      navigationState.controller.abort();
      if (navigationState.pending) {
        setNavigationState(
          false,
          navigationState.from ?? current,
          navigationState.to ?? current,
        );
      }
    }
    const controller = new AbortController();
    const request = ++navigationState.value;
    navigationState.controller = controller;
    setNavigationState(true, from, candidate);
    return { request, controller };
  };

  /** @param {number} request @param {AbortController} controller @param {RouteLocation} from @param {RouteLocation} to */
  const finishAsyncNavigation = (request, controller, from, to) => {
    if (request !== navigationState.value) return;
    navigationState.controller = undefined;
    controller.abort();
    if (navigationState.pending) setNavigationState(false, from, to);
  };

  /** @param {string} to @param {boolean} replace */
  const navigate = (to, replace) => {
    let target;
    let candidate;
    try {
      target = resolveTarget(to, current.url, basePath);
      if (
        target.origin !== origin ||
        pathWithinBase(target.pathname, basePath) === null
      ) {
        return false;
      }
      candidate = matchCompiled(routes, target, basePath);
    } catch (error) {
      reportError(error);
      return false;
    }
    if (target.href === current.url) {
      cancelActiveNavigation();
      return true;
    }
    if (!locationRequiresAsync(candidate)) {
      cancelActiveNavigation();
      return commitNavigation(candidate, target, replace);
    }
    const from = current;
    const { request, controller } = beginAsyncNavigation(candidate, from);
    return resolveLocation(candidate, from, controller.signal)
      .then((resolved) => {
        if (request !== navigationState.value || resolved === false) return false;
        return commitNavigation(resolved, target, replace);
      })
      .catch((error) => {
        if (
          request === navigationState.value &&
          !controller.signal.aborted
        ) {
          reportError(error, candidate);
        }
        return false;
      })
      .finally(() => finishAsyncNavigation(request, controller, from, candidate));
  };

  /** @param {PopStateEvent} _event */
  const handlePopState = (_event) => {
    let candidate;
    try {
      candidate = matchCompiled(
        routes,
        new URL(window.location.href),
        basePath,
      );
    } catch (error) {
      reportError(error);
      window.history.replaceState(window.history.state, "", current.url);
      return;
    }
    const from = current;
    if (!locationRequiresAsync(candidate)) {
      cancelActiveNavigation();
      const prepared = prepareViews(candidate);
      if (prepared === false) {
        window.history.replaceState(window.history.state, "", current.url);
      } else {
        commitTransitions(prepared.transitions, reportError, candidate);
        initialization.done = true;
      }
      return;
    }
    const { request, controller } = beginAsyncNavigation(candidate, from);
    resolveLocation(candidate, from, controller.signal)
      .then((resolved) => {
        if (request !== navigationState.value) return;
        if (resolved === false) {
          window.history.replaceState(window.history.state, "", current.url);
          return;
        }
        const prepared = prepareViews(resolved);
        if (prepared === false) {
          window.history.replaceState(window.history.state, "", current.url);
        } else {
          commitTransitions(prepared.transitions, reportError, resolved);
          initialization.done = true;
        }
      })
      .catch((error) => {
        if (request === navigationState.value && !controller.signal.aborted) {
          reportError(error, candidate);
          window.history.replaceState(window.history.state, "", current.url);
        }
      })
      .finally(() => finishAsyncNavigation(request, controller, from, candidate));
  };

  const syncLocation = () => {
    try {
      current = matchCompiled(routes, new URL(window.location.href), basePath);
    } catch (error) {
      reportError(error, current);
      window.history.replaceState(window.history.state, "", current.url);
    }
  };

  const router = Object.freeze({
    current: () => current,
    href: (/** @type {string} */ to) =>
      resolveTarget(to, current.url, basePath).href,
    navigate: (
      /** @type {string} */ to,
      /** @type {import("../types/index.d.ts").NavigateOptions} */ navigationOptions = {},
    ) => navigate(to, navigationOptions.replace === true),
    reportError,
    navigationPending: () => navigationState.pending,
    onNavigation(/** @type {(snapshot: NavigationSnapshot) => void} */ listener) {
      if (typeof listener !== "function") {
        throw new TypeError("Router navigation listener must be a function.");
      }
      navigationState.listeners.add(listener);
      return () => navigationState.listeners.delete(listener);
    },
  });
  routerInternals.set(router, {
    basePath,
    origin,
    views,
    routes,
    loaded,
    pending,
    initialization,
    navigationState,
    loadRouteComponent,
    resolveLocation,
    locationRequiresAsync,
    beginAsyncNavigation,
    finishAsyncNavigation,
    prepareViews,
    notFound: options.notFound,
    handlePopState,
    syncLocation,
  });
  return router;
}
