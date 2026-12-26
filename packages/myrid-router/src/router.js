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
/** @typedef {import("../types/index.d.ts").RouteLocation} RouteLocation */
/** @typedef {import("../types/index.d.ts").RouteDefinition} RouteDefinition */
/** @typedef {import("../types/index.d.ts").RouterOptions} RouterOptions */

/**
 * Compile route definitions and create a native History API controller.
 *
 * @param {readonly RouteDefinition[]} definitions
 * @param {RouterOptions} [options]
 * @returns {import("../types/index.d.ts").Router}
 */
export function createRouter(definitions, options = {}) {
  if (typeof window === "undefined") {
    throw new Error("createRouter must run in a browser window.");
  }
  if (options.notFound !== undefined && typeof options.notFound !== "function") {
    throw new TypeError("Router notFound must be a component function.");
  }
  if (options.onError !== undefined && typeof options.onError !== "function") {
    throw new TypeError("Router onError must be a function.");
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
  /** @type {{done: boolean, pending?: Promise<void>}} */
  const initialization = { done: false };

  /** @param {CompiledRoute} route @returns {Promise<RouteComponent>} */
  const loadRouteComponent = (route) => {
    const cached = loaded.get(route.path);
    if (cached !== undefined) return Promise.resolve(cached);
    const inFlight = pending.get(route.path);
    if (inFlight !== undefined) return inFlight;
    const loader = route.load;
    if (loader === undefined) {
      return Promise.reject(new TypeError(`Route '${route.path}' does not have a loader.`));
    }
    const loading = Promise.resolve().then(() => loader()).then((component) => {
      if (typeof component !== "function") {
        throw new TypeError(`Route loader for '${route.path}' must resolve to a component function.`);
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

  const navigationState = { value: 0 };
  /** @param {RouteLocation} candidate @param {URL} target @param {boolean} replace */
  const commitNavigation = (candidate, target, replace) => {
    const prepared = prepareViews(candidate);
    if (prepared === false) return false;
    try {
      if (replace) window.history.replaceState(window.history.state, "", target.href);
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

  /** @param {string} to @param {boolean} replace */
  const navigate = (to, replace) => {
    let target;
    let candidate;
    try {
      target = resolveTarget(to, current.url, basePath);
      if (target.origin !== origin || pathWithinBase(target.pathname, basePath) === null) {
        return false;
      }
      candidate = matchCompiled(routes, target, basePath);
    } catch (error) {
      reportError(error);
      return false;
    }
    if (target.href === current.url) {
      navigationState.value += 1;
      return true;
    }

    const route = routeFor(routes, candidate);
    if (route?.load !== undefined) {
      const request = ++navigationState.value;
      return loadRouteComponent(route).then(() => {
        if (request !== navigationState.value) return false;
        return commitNavigation(candidate, target, replace);
      }).catch((error) => {
        if (request === navigationState.value) reportError(error, candidate);
        return false;
      });
    }
    navigationState.value += 1;
    return commitNavigation(candidate, target, replace);
  };

  /** @param {PopStateEvent} _event */
  const handlePopState = (_event) => {
    let candidate;
    try {
      candidate = matchCompiled(routes, new URL(window.location.href), basePath);
    } catch (error) {
      reportError(error);
      window.history.replaceState(window.history.state, "", current.url);
      return;
    }
    const route = routeFor(routes, candidate);
    if (route?.load !== undefined) {
      const request = ++navigationState.value;
      loadRouteComponent(route).then(() => {
        if (request !== navigationState.value) return;
        const prepared = prepareViews(candidate);
        if (prepared === false) window.history.replaceState(window.history.state, "", current.url);
        else {
          commitTransitions(prepared.transitions, reportError, candidate);
          initialization.done = true;
        }
      }).catch((error) => {
        if (request === navigationState.value) {
          reportError(error, candidate);
          window.history.replaceState(window.history.state, "", current.url);
        }
      });
      return;
    }
    navigationState.value += 1;
    const prepared = prepareViews(candidate);
    if (prepared === false) window.history.replaceState(window.history.state, "", current.url);
    else commitTransitions(prepared.transitions, reportError, candidate);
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
    href: (/** @type {string} */ to) => resolveTarget(to, current.url, basePath).href,
    navigate: (
      /** @type {string} */ to,
      /** @type {import("../types/index.d.ts").NavigateOptions} */ navigationOptions = {},
    ) => navigate(to, navigationOptions.replace === true),
    reportError,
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
    prepareViews,
    notFound: options.notFound,
    handlePopState,
    syncLocation,
  });
  return router;
}
