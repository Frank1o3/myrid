// @ts-check

import { createOwner, insert, onCleanup } from "@myrid/runtime";

/** @typedef {(location: RouteLocation) => Node} RouteComponent */
/** @typedef {{path: string, component?: RouteComponent, load?: () => Promise<RouteComponent>, segments: RouteSegment[], staticCount: number}} CompiledRoute */
/** @typedef {{parameter: string} | {value: string}} RouteSegment */
/** @typedef {import("../types/index.d.ts").RouteLocation} RouteLocation */
/** @typedef {import("../types/index.d.ts").RouteDefinition} RouteDefinition */
/** @typedef {import("../types/index.d.ts").RouterOptions} RouterOptions */
/** @typedef {{commit: () => void, rollback: () => void}} ViewTransition */
/** @typedef {(location: RouteLocation) => ViewTransition | false} ViewPreparer */
/** @typedef {{previous: RouteLocation, transitions: ViewTransition[]}} PreparedViews */
/** @typedef {{basePath: string, origin: string, views: Set<ViewPreparer>, routes: CompiledRoute[], loaded: Map<string, RouteComponent>, pending: Map<string, Promise<RouteComponent>>, initialization: {done: boolean, pending?: Promise<void>}, navigationState: {value: number}, loadRouteComponent: (route: CompiledRoute) => Promise<RouteComponent>, prepareViews: (location: RouteLocation) => PreparedViews | false, notFound?: RouteComponent, handlePopState: (event: PopStateEvent) => void, syncLocation: () => void, listenerController?: AbortController}} RouterInternal */

/** @type {WeakMap<object, RouterInternal>} */
const routerInternals = new WeakMap();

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

/**
 * Match a URL using deterministic static-before-dynamic precedence.
 *
 * @param {readonly RouteDefinition[]} definitions
 * @param {string | URL} value
 * @param {string} [basePath]
 * @returns {RouteLocation}
 */
export function matchRoute(definitions, value, basePath = "/") {
  const routes = compileRoutes(definitions);
  const base = normalizeBasePath(basePath);
  const url = value instanceof URL ? value : new URL(value, "http://myrid.invalid/");
  return matchCompiled(routes, url, base);
}

/**
 * Render and replace only the active route subtree. The shell that contains this component stays
 * mounted across transitions.
 *
 * @param {{router: import("../types/index.d.ts").Router, id?: string, className?: string}} props
 * @returns {HTMLElement}
 */
export function RouterView(props) {
  const internals = routerInternals.get(props.router);
  if (internals === undefined) {
    throw new TypeError("RouterView expects a router created by createRouter.");
  }
  const host = document.createElement("div");
  host.setAttribute("data-myrid-router-view", "");
  if (props.id !== undefined) host.id = props.id;
  if (props.className !== undefined) host.className = props.className;
  /** @type {ReturnType<typeof createOwner> | undefined} */
  let activeOwner;

  /** @type {ViewPreparer} */
  const prepare = (location) => {
    /** @type {Node | undefined} */
    let routeNode;
    let nextOwner;
    try {
      nextOwner = createOwner((scope) => {
        const component = findComponent(internals, location);
        let rendered;
        if (component === undefined) {
          const notFound = document.createElement("p");
          notFound.setAttribute("role", "status");
          notFound.textContent = "Not found";
          rendered = notFound;
        } else {
          rendered = component(location);
        }
        if (!(rendered instanceof Node)) {
          throw new TypeError("Myrid route component must return a DOM Node.");
        }
        if (!(rendered instanceof DocumentFragment) && rendered.parentNode !== null) {
          throw new TypeError("Myrid route component must return a detached DOM Node.");
        }
        const stagedFragment = document.createDocumentFragment();
        stagedFragment.appendChild(rendered);
        routeNode = stagedFragment;
        const nodes = [...stagedFragment.childNodes];
        scope.onCleanup(() => {
          for (const node of nodes) node.parentNode?.removeChild(node);
        });
      });
    } catch (error) {
      props.router.reportError(error, location);
      return false;
    }
    if (routeNode === undefined) {
      nextOwner.dispose();
      props.router.reportError(new Error("Router route preparation returned no DOM node."), location);
      return false;
    }
    const preparedNode = routeNode;

    let settled = false;
    return {
      commit() {
        if (settled) return;
        settled = true;
        const previous = activeOwner;
        host.replaceChildren(preparedNode);
        activeOwner = nextOwner;
        if (previous !== undefined) {
          try {
            previous.dispose();
          } catch (error) {
            props.router.reportError(error, location);
          }
        }
      },
      rollback() {
        if (settled) return;
        settled = true;
        nextOwner.dispose();
      },
    };
  };

  internals.views.add(prepare);
  if (internals.listenerController === undefined) {
    internals.syncLocation();
    const controller = new AbortController();
    internals.listenerController = controller;
    window.addEventListener("popstate", (event) => {
      internals.handlePopState(event);
    }, { signal: controller.signal });
    document.addEventListener("click", (event) => {
      handleDocumentClick(/** @type {MouseEvent} */ (event), props.router, internals);
    }, { signal: controller.signal });
  }
  if (internals.initialization.done) {
    const transition = prepare(props.router.current());
    if (transition !== false) transition.commit();
  } else if (internals.initialization.pending === undefined) {
    const initialLocation = props.router.current();
    const initialRoute = routeFor(internals.routes, initialLocation);
    if (initialRoute?.load !== undefined) {
      const request = ++internals.navigationState.value;
      /** @type {Promise<void>} */
      let initialLoad;
      initialLoad = internals.loadRouteComponent(initialRoute).then(() => {
        if (request !== internals.navigationState.value) return;
        const prepared = internals.prepareViews(props.router.current());
        if (prepared !== false) {
          commitTransitions(prepared.transitions, props.router.reportError, props.router.current());
          internals.initialization.done = true;
        }
      }).catch(/** @param {unknown} error */ (error) => {
        if (request === internals.navigationState.value) props.router.reportError(error, initialLocation);
      }).finally(() => {
        if (internals.initialization.pending === initialLoad) {
          internals.initialization.pending = undefined;
        }
      });
      internals.initialization.pending = initialLoad;
    } else {
      const prepared = internals.prepareViews(initialLocation);
      if (prepared !== false) {
        commitTransitions(prepared.transitions, props.router.reportError, initialLocation);
        internals.initialization.done = true;
      }
    }
  }
  onCleanup(() => {
    internals.views.delete(prepare);
    if (internals.views.size === 0) {
      internals.listenerController?.abort();
      internals.listenerController = undefined;
    }
    activeOwner?.dispose();
    activeOwner = undefined;
  });
  return host;
}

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
    anchor.setAttribute("download", props.download === true ? "" : String(props.download));
  }
  if (props.rel !== undefined) anchor.rel = props.rel;
  if (props.ariaLabel !== undefined) anchor.setAttribute("aria-label", props.ariaLabel);
  if (props.replace === true) anchor.setAttribute("data-myrid-replace", "");
  insert(anchor, () => props.children);
  return anchor;
}

/** @param {readonly RouteDefinition[]} definitions */
function compileRoutes(definitions) {
  if (!Array.isArray(definitions)) {
    throw new TypeError("createRouter expects an array of route definitions.");
  }
  /** @type {CompiledRoute[]} */
  const compiled = definitions.map((route) => {
    const isStatic = typeof route.component === "function";
    const isLazy = typeof route.load === "function";
    if (isStatic === isLazy) {
      throw new TypeError(`Route '${route.path}' must define exactly one of component or load.`);
    }
    const path = normalizeRoutePath(route.path);
    const rawSegments = path === "/" ? [] : path.slice(1).split("/");
    const names = new Set();
    const segments = rawSegments.map((segment) => {
      if (segment.startsWith(":")) {
        const parameter = segment.slice(1);
        if (!/^[A-Za-z_][A-Za-z0-9_]*$/.test(parameter) || names.has(parameter)) {
          throw new TypeError(`Invalid or duplicate route parameter in '${path}'.`);
        }
        names.add(parameter);
        return { parameter };
      }
      return { value: decodeSegment(segment, path) };
    });
    return {
      path,
      ...(isStatic ? { component: route.component } : { load: route.load }),
      segments,
      staticCount: segments.filter((segment) => "value" in segment).length,
    };
  });

  for (let index = 0; index < compiled.length; index += 1) {
    for (let otherIndex = index + 1; otherIndex < compiled.length; otherIndex += 1) {
      const left = compiled[index];
      const right = compiled[otherIndex];
      if (
        left.segments.length === right.segments.length &&
        left.staticCount === right.staticCount &&
        patternsOverlap(left, right)
      ) {
        throw new TypeError(`Ambiguous routes '${left.path}' and '${right.path}' have equal precedence.`);
      }
    }
  }
  return compiled.sort((left, right) => right.staticCount - left.staticCount || left.path.localeCompare(right.path));
}

/** @param {CompiledRoute} left @param {CompiledRoute} right */
function patternsOverlap(left, right) {
  return left.segments.every((segment, index) => {
    const other = right.segments[index];
    return !("value" in segment) || !("value" in other) || segment.value === other.value;
  });
}

/** @param {CompiledRoute[]} routes @param {URL} url @param {string} basePath */
function matchCompiled(routes, url, basePath) {
  const path = pathWithinBase(url.pathname, basePath);
  if (path === null) return makeLocation("not-found", normalizePathname(url.pathname), url, {});
  const parts = path === "/" ? [] : path.slice(1).split("/").map((part) => decodeSegment(part, path));
  for (const route of routes) {
    if (route.segments.length !== parts.length) continue;
    /** @type {Record<string, string>} */
    const params = Object.create(null);
    let matches = true;
    for (let index = 0; index < parts.length; index += 1) {
      const segment = route.segments[index];
      if ("parameter" in segment) {
        params[segment.parameter] = parts[index];
      } else if (segment.value !== parts[index]) {
        matches = false;
        break;
      }
    }
    if (matches) return makeLocation("matched", path, url, params, route.path);
  }
  return makeLocation("not-found", path, url, {});
}

/** @param {RouteLocation["status"]} status @param {string} path @param {URL} url @param {Record<string, string>} params @param {string} [pattern] */
function makeLocation(status, path, url, params, pattern) {
  return Object.freeze({
    status,
    path,
    params: Object.freeze(params),
    query: new URLSearchParams(url.search),
    hash: url.hash,
    url: url.href,
    ...(pattern === undefined ? {} : { pattern }),
  });
}

/** @param {string} value @param {string} [description] */
function normalizeRoutePath(value, description = "route path") {
  if (
    typeof value !== "string" ||
    !value.startsWith("/") ||
    value.includes("?") ||
    value.includes("#") ||
    value.includes("\\")
  ) {
    throw new TypeError(`${description} must be an absolute path without query, hash, or backslash.`);
  }
  const path = normalizePathname(value);
  if (path !== "/" && path.slice(1).split("/").some((part) => part.length === 0)) {
    throw new TypeError(`${description} cannot contain empty path segments.`);
  }
  return path;
}

/** @param {string} value */
function normalizeBasePath(value) {
  const path = normalizeRoutePath(value, "basePath");
  if (path.split("/").some((segment) => segment.startsWith(":"))) {
    throw new TypeError("basePath cannot contain dynamic parameters.");
  }
  return path;
}

/** @param {string} path */
function normalizePathname(path) {
  const trimmed = path.replace(/\/+$/, "");
  return trimmed.length === 0 ? "/" : trimmed;
}

/** @param {string} pathname @param {string} basePath */
function pathWithinBase(pathname, basePath) {
  const normalized = normalizePathname(pathname);
  if (basePath === "/") return normalized;
  if (normalized === basePath) return "/";
  return normalized.startsWith(`${basePath}/`) ? normalized.slice(basePath.length) : null;
}

/** @param {string} value @param {string} path */
function decodeSegment(value, path) {
  let decoded;
  try {
    decoded = decodeURIComponent(value);
  } catch {
    throw new TypeError(`Route path '${path}' contains an invalid percent escape.`);
  }
  if (decoded.includes("/") || decoded.includes("\\")) {
    throw new TypeError(`Route path '${path}' contains an encoded path separator.`);
  }
  return decoded;
}

/** @param {string} value @param {string} currentUrl @param {string} basePath */
function resolveTarget(value, currentUrl, basePath) {
  if (typeof value !== "string" || value.length === 0) {
    throw new TypeError("Router navigation target must be a non-empty URL string.");
  }
  let target = new URL(value, currentUrl);
  if (basePath !== "/" && value.startsWith("/") && !value.startsWith("//")) {
    if (pathWithinBase(target.pathname, basePath) === null) {
      target = new URL(
        `${basePath}${normalizePathname(target.pathname) === "/" ? "" : normalizePathname(target.pathname)}${target.search}${target.hash}`,
        target.origin,
      );
    }
  }
  target.pathname = normalizePathname(target.pathname);
  return target;
}

/** @param {MouseEvent} event @param {import("../types/index.d.ts").Router} router @param {{basePath: string, origin: string}} internals */
function handleDocumentClick(event, router, internals) {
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
  if (url.origin !== internals.origin || pathWithinBase(url.pathname, internals.basePath) === null) {
    return;
  }
  event.preventDefault();
  router.navigate(anchor.href, { replace: anchor.hasAttribute("data-myrid-replace") });
}

/** @param {ViewTransition[]} transitions @param {(error: unknown, location?: RouteLocation) => void} report @param {RouteLocation} location */
function rollbackTransitions(transitions, report, location) {
  for (const transition of transitions.reverse()) {
    try {
      transition.rollback();
    } catch (error) {
      report(error, location);
    }
  }
}

/** @param {ViewTransition[]} transitions @param {(error: unknown, location?: RouteLocation) => void} report @param {RouteLocation} location */
function commitTransitions(transitions, report, location) {
  for (const transition of transitions) {
    try {
      transition.commit();
    } catch (error) {
      report(error, location);
    }
  }
}

/** @param {RouterInternal} internals @param {RouteLocation} location */
function findComponent(internals, location) {
  if (location.status === "matched") {
    const route = routeFor(internals.routes, location);
    return route === undefined ? undefined : internals.loaded.get(route.path) ?? route.component;
  }
  return internals.notFound;
}

/** @param {CompiledRoute[]} routes @param {RouteLocation} location */
function routeFor(routes, location) {
  return location.status === "matched"
    ? routes.find((route) => route.path === location.pattern)
    : undefined;
}
