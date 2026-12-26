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

/** @param {readonly RouteDefinition[]} definitions */
export function compileRoutes(definitions) {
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
export function matchCompiled(routes, url, basePath) {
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

/** @param {CompiledRoute[]} routes @param {RouteLocation} location */
export function routeFor(routes, location) {
  return location.status === "matched"
    ? routes.find((route) => route.path === location.pattern)
    : undefined;
}
