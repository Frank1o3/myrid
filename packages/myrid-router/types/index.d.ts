import type { Component, MyridChildren } from "@myrid/runtime";

/** A route component's current matched URL and extracted parameters. */
export interface RouteLocation {
  readonly status: "matched" | "not-found";
  readonly path: string;
  readonly params: Readonly<Record<string, string>>;
  readonly query: URLSearchParams;
  readonly hash: string;
  readonly url: string;
  readonly pattern?: string;
  /** Results from route data loaders, keyed by their normalized route paths. */
  readonly data?: Readonly<Record<string, unknown>>;
}

/** Props passed to nested route layouts. Children are lazy Myrid content. */
export type RouteLayoutProps = RouteLocation & { readonly children?: MyridChildren };

/** Shared fields for route definitions. */
interface RouteBase {
  readonly path: string;
  /** Wrapper for this route and all nested routes. */
  readonly layout?: Component<RouteLayoutProps>;
  /** Return false to cancel entry. The signal aborts when navigation is superseded. */
  readonly beforeEnter?: (
    location: RouteLocation,
    signal: AbortSignal,
  ) => boolean | void | Promise<boolean | void>;
  /** Load route data before view commit. Results are keyed by this route's path. */
  readonly loadData?: (
    location: RouteLocation,
    signal: AbortSignal,
  ) => unknown | Promise<unknown>;
}

/** Child paths are relative to their parent; top-level paths start with `/`. */
export type RouteDefinition =
  | (RouteBase & {
      readonly component: Component<RouteLocation>;
      readonly load?: never;
      readonly children?: readonly RouteDefinition[];
    })
  | (RouteBase & {
      readonly component?: never;
      readonly load: () => Promise<Component<RouteLocation>>;
      readonly children?: readonly RouteDefinition[];
    })
  | (RouteBase & {
      readonly component?: never;
      readonly load?: never;
      readonly children: readonly RouteDefinition[];
    });

/** Snapshot emitted while an asynchronous navigation is preparing. */
export interface NavigationSnapshot {
  readonly pending: boolean;
  readonly from: RouteLocation;
  readonly to: RouteLocation;
}

/** Router construction and navigation options. */
export interface RouterOptions {
  readonly basePath?: string;
  readonly notFound?: Component<RouteLocation>;
  readonly onError?: (error: unknown, location: RouteLocation) => void;
  readonly beforeNavigate?: (
    to: RouteLocation,
    from: RouteLocation,
    signal: AbortSignal,
  ) => boolean | void | Promise<boolean | void>;
}

/** Options for one programmatic navigation. */
export interface NavigateOptions {
  readonly replace?: boolean;
}

/** A browser History API router. */
export interface Router {
  current(): RouteLocation;
  href(to: string): string;
  navigate(to: string, options?: NavigateOptions): boolean | Promise<boolean>;
  reportError(error: unknown, location?: RouteLocation): void;
  navigationPending(): boolean;
  onNavigation(listener: (snapshot: NavigationSnapshot) => void): () => void;
}

export declare function createRouter(
  routes: readonly RouteDefinition[],
  options?: RouterOptions,
): Router;

export declare function matchRoute(
  routes: readonly RouteDefinition[],
  url: string | URL,
  basePath?: string,
): RouteLocation;

export declare function RouterView(props: {
  router: Router;
  id?: string;
  className?: string;
}): Node;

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
