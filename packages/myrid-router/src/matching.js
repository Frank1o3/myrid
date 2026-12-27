// @ts-check

import {
  decodeSegment,
  normalizeBasePath,
  normalizePathname,
  normalizeRoutePath,
  pathWithinBase,
} from "./paths.js";

/** @typedef {import("./internals.js").CompiledRoute} CompiledRoute */
/** @typedef {import("../types/index.d.ts").RouteLocation} RouteLocation */
/** @typedef {import("../types/index.d.ts").RouteDefinition} RouteDefinition */
/** @typedef {import("./internals.js").RouteComponent} RouteComponent */
/** @typedef {import("./internals.js").RouteLayout} RouteLayout */
/** @typedef {import("./internals.js").RouteGuard} RouteGuard */
/** @typedef {import("./internals.js").RouteDataLoader} RouteDataLoader */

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
  const url =
    value instanceof URL ? value : new URL(value, "http://myrid.invalid/");
  return matchCompiled(routes, url, base);
}

/** @param {readonly RouteDefinition[]} definitions */
export function compileRoutes(definitions) {
  if (!Array.isArray(definitions)) {
    throw new TypeError("createRouter expects an array of route definitions.");
  }
  /** @type {CompiledRoute[]} */
  const compiled = [];
  /** @param {readonly RouteDefinition[]} routes @param {string | undefined} parentPath @param {RouteLayout[]} inheritedLayouts @param {RouteGuard[]} inheritedGuards @param {Array<{path: string, load: RouteDataLoader}>} inheritedLoaders */
  const visit = (
    routes,
    parentPath,
    inheritedLayouts,
    inheritedGuards,
    inheritedLoaders,
  ) => {
    for (const route of routes) {
      if (route === null || typeof route !== "object") {
        throw new TypeError("Route definitions must be objects.");
      }
      const path = parentPath === undefined
        ? normalizeRoutePath(route.path)
        : joinChildPath(parentPath, route.path);
      const isStatic = typeof route.component === "function";
      const isLazy = typeof route.load === "function";
      const hasChildren = route.children !== undefined && route.children.length > 0;
      if (isStatic === isLazy) {
        if (isStatic || !hasChildren) {
          throw new TypeError(
            `Route '${path}' must define exactly one of component or load, unless it only declares children.`,
          );
        }
      }
      if (route.children !== undefined && !Array.isArray(route.children)) {
        throw new TypeError(`Route '${path}' children must be an array.`);
      }
      if (route.layout !== undefined && typeof route.layout !== "function") {
        throw new TypeError(`Route '${path}' layout must be a component function.`);
      }
      if (route.beforeEnter !== undefined && typeof route.beforeEnter !== "function") {
        throw new TypeError(`Route '${path}' beforeEnter must be a function.`);
      }
      if (route.loadData !== undefined && typeof route.loadData !== "function") {
        throw new TypeError(`Route '${path}' loadData must be a function.`);
      }

      const layouts = route.layout === undefined
        ? inheritedLayouts
        : [...inheritedLayouts, route.layout];
      const guards = route.beforeEnter === undefined
        ? inheritedGuards
        : [...inheritedGuards, route.beforeEnter];
      const dataLoaders = route.loadData === undefined
        ? inheritedLoaders
        : [...inheritedLoaders, { path, load: route.loadData }];
      if (isStatic || isLazy) {
        const rawSegments = path === "/" ? [] : path.slice(1).split("/");
        const names = new Set();
        const segments = rawSegments.map((segment) => {
          if (segment.startsWith(":")) {
            const parameter = segment.slice(1);
            if (
              !/^[A-Za-z_][A-Za-z0-9_]*$/.test(parameter) ||
              names.has(parameter)
            ) {
              throw new TypeError(
                `Invalid or duplicate route parameter in '${path}'.`,
              );
            }
            names.add(parameter);
            return { parameter };
          }
          return { value: decodeSegment(segment, path) };
        });
        compiled.push({
          path,
          ...(isStatic ? { component: route.component } : { load: route.load }),
          layouts,
          guards,
          dataLoaders,
          segments,
          staticCount: segments.filter((segment) => "value" in segment).length,
        });
      }
      if (route.children !== undefined) {
        visit(route.children, path, layouts, guards, dataLoaders);
      }
    }
  };
  visit(definitions, undefined, [], [], []);

  for (let index = 0; index < compiled.length; index += 1) {
    for (
      let otherIndex = index + 1;
      otherIndex < compiled.length;
      otherIndex += 1
    ) {
      const left = compiled[index];
      const right = compiled[otherIndex];
      if (
        left.segments.length === right.segments.length &&
        left.staticCount === right.staticCount &&
        patternsOverlap(left, right)
      ) {
        throw new TypeError(
          `Ambiguous routes '${left.path}' and '${right.path}' have equal precedence.`,
        );
      }
    }
  }
  return compiled.sort(
    (left, right) =>
      right.staticCount - left.staticCount ||
      left.path.localeCompare(right.path),
  );
}

/** @param {string} parent @param {string} child */
function joinChildPath(parent, child) {
  if (typeof child !== "string" || child.startsWith("/")) {
    throw new TypeError("Nested route paths must be relative to their parent.");
  }
  if (child === "") return parent;
  return normalizeRoutePath(`${parent === "/" ? "" : parent}/${child}`);
}

/** @param {CompiledRoute} left @param {CompiledRoute} right */
function patternsOverlap(left, right) {
  return left.segments.every((segment, index) => {
    const other = right.segments[index];
    return (
      !("value" in segment) ||
      !("value" in other) ||
      segment.value === other.value
    );
  });
}

/** @param {CompiledRoute[]} routes @param {URL} url @param {string} basePath */
export function matchCompiled(routes, url, basePath) {
  const path = pathWithinBase(url.pathname, basePath);
  if (path === null)
    return makeLocation("not-found", normalizePathname(url.pathname), url, {});
  const parts =
    path === "/"
      ? []
      : path
          .slice(1)
          .split("/")
          .map((part) => decodeSegment(part, path));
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

/** @param {CompiledRoute[]} routes @param {RouteLocation} location */
export function routeFor(routes, location) {
  return location.status === "matched"
    ? routes.find((route) => route.path === location.pattern)
    : undefined;
}
