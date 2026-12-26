import type { Component, MyridChildren } from "@myrid/runtime";

/** A route component's current matched URL and extracted parameters. */
export interface RouteLocation {
  readonly status: "matched" | "not-found";
  /** Normalized path relative to the router base path, without a trailing slash except `/`. */
  readonly path: string;
  /** Decoded dynamic path parameters. */
  readonly params: Readonly<Record<string, string>>;
  /** Query parameters from the current URL. */
  readonly query: URLSearchParams;
  /** Hash fragment, including its leading `#`, or an empty string. */
  readonly hash: string;
  /** Absolute current URL. */
  readonly url: string;
  /** Normalized route definition path when matched. */
  readonly pattern?: string;
}

/** A synchronously rendered route or a route whose component is loaded on demand. */
export type RouteDefinition = StaticRouteDefinition | LazyRouteDefinition;

export interface StaticRouteDefinition {
  readonly path: string;
  readonly component: Component<RouteLocation>;
}

export interface LazyRouteDefinition {
  readonly path: string;
  readonly load: () => Promise<Component<RouteLocation>>;
}

/** Router construction and navigation options. */
export interface RouterOptions {
  /** Browser pathname prefix, such as `/console`; defaults to `/`. */
  readonly basePath?: string;
  /** Component shown for paths that do not match a route. */
  readonly notFound?: Component<RouteLocation>;
  /** Receives route render and navigation failures. */
  readonly onError?: (error: unknown, location: RouteLocation) => void;
}

/** Options for one programmatic navigation. */
export interface NavigateOptions {
  /** Replace the current history entry instead of pushing one. */
  readonly replace?: boolean;
}

/** A browser History API router. */
export interface Router {
  /** Return the current immutable route snapshot. */
  current(): RouteLocation;
  /** Resolve a route path to an absolute href while applying the configured base path. */
  href(to: string): string;
  /** Navigate internally. Returns false if the URL is outside the base or route rendering fails. */
  navigate(to: string, options?: NavigateOptions): boolean | Promise<boolean>;
  /** Report a route rendering or navigation error through the configured handler. */
  reportError(error: unknown, location?: RouteLocation): void;
}

/** Create a deterministic router for absolute, root-relative route definitions. */
export declare function createRouter(routes: readonly RouteDefinition[], options?: RouterOptions): Router;

/** Match a URL using the same path precedence and base-path rules as `createRouter`. */
export declare function matchRoute(
  routes: readonly RouteDefinition[],
  url: string | URL,
  basePath?: string,
): RouteLocation;

/** A persistent route outlet. Only the active route component owner is replaced on navigation. */
export declare function RouterView(props: { router: Router; id?: string; className?: string }): Node;

/** An accessible anchor that participates in same-origin client navigation. */
export declare function Link(props: {
  router: Router;
  to: string;
  children?: MyridChildren;
  id?: string;
  className?: string;
  target?: string;
  download?: boolean | string;
  rel?: string;
  ariaLabel?: string;
  replace?: boolean;
}): HTMLAnchorElement;
