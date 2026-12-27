// @ts-check

/** @param {string} value @param {string} [description] */
export function normalizeRoutePath(value, description = "route path") {
  if (
    typeof value !== "string" ||
    !value.startsWith("/") ||
    value.includes("?") ||
    value.includes("#") ||
    value.includes("\\")
  ) {
    throw new TypeError(
      `${description} must be an absolute path without query, hash, or backslash.`,
    );
  }
  const path = normalizePathname(value);
  if (
    path !== "/" &&
    path
      .slice(1)
      .split("/")
      .some((part) => part.length === 0)
  ) {
    throw new TypeError(`${description} cannot contain empty path segments.`);
  }
  return path;
}

/** @param {string} value */
export function normalizeBasePath(value) {
  const path = normalizeRoutePath(value, "basePath");
  if (path.split("/").some((segment) => segment.startsWith(":"))) {
    throw new TypeError("basePath cannot contain dynamic parameters.");
  }
  return path;
}

/** @param {string} path */
export function normalizePathname(path) {
  const trimmed = path.replace(/\/+$/, "");
  return trimmed.length === 0 ? "/" : trimmed;
}

/** @param {string} pathname @param {string} basePath */
export function pathWithinBase(pathname, basePath) {
  const normalized = normalizePathname(pathname);
  if (basePath === "/") return normalized;
  if (normalized === basePath) return "/";
  return normalized.startsWith(`${basePath}/`)
    ? normalized.slice(basePath.length)
    : null;
}

/** @param {string} value @param {string} path */
export function decodeSegment(value, path) {
  let decoded;
  try {
    decoded = decodeURIComponent(value);
  } catch {
    throw new TypeError(
      `Route path '${path}' contains an invalid percent escape.`,
    );
  }
  if (decoded.includes("/") || decoded.includes("\\")) {
    throw new TypeError(
      `Route path '${path}' contains an encoded path separator.`,
    );
  }
  return decoded;
}

/** @param {string} value @param {string} currentUrl @param {string} basePath */
export function resolveTarget(value, currentUrl, basePath) {
  if (typeof value !== "string" || value.length === 0) {
    throw new TypeError(
      "Router navigation target must be a non-empty URL string.",
    );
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
