// @ts-check

/** @typedef {(location: RouteLocation) => Node} RouteComponent */
/** @typedef {(props: import("../types/index.d.ts").RouteLayoutProps) => Node} RouteLayout */
/** @typedef {(location: RouteLocation, signal: AbortSignal) => boolean | void | Promise<boolean | void>} RouteGuard */
/** @typedef {(location: RouteLocation, signal: AbortSignal) => unknown | Promise<unknown>} RouteDataLoader */
/** @typedef {{path: string, component?: RouteComponent, load?: () => Promise<RouteComponent>, layouts: RouteLayout[], guards: RouteGuard[], dataLoaders: Array<{path: string, load: RouteDataLoader}>, segments: RouteSegment[], staticCount: number}} CompiledRoute */
/** @typedef {{parameter: string} | {value: string}} RouteSegment */
/** @typedef {import("../types/index.d.ts").RouteLocation} RouteLocation */
/** @typedef {{commit: () => void, rollback: () => void}} ViewTransition */
/** @typedef {(location: RouteLocation) => ViewTransition | false} ViewPreparer */
/** @typedef {{previous: RouteLocation, transitions: ViewTransition[]}} PreparedViews */
/** @typedef {{basePath: string, origin: string, views: Set<ViewPreparer>, routes: CompiledRoute[], loaded: Map<string, RouteComponent>, pending: Map<string, Promise<RouteComponent>>, initialization: {done: boolean, pending?: Promise<void>}, navigationState: {value: number, controller?: AbortController, pending: boolean, from?: RouteLocation, to?: RouteLocation, listeners: Set<(snapshot: import("../types/index.d.ts").NavigationSnapshot) => void>}, loadRouteComponent: (route: CompiledRoute) => Promise<RouteComponent>, resolveLocation: (location: RouteLocation, from: RouteLocation, signal: AbortSignal) => Promise<RouteLocation | false>, locationRequiresAsync: (location: RouteLocation) => boolean, beginAsyncNavigation: (candidate: RouteLocation, from: RouteLocation) => {request: number, controller: AbortController}, finishAsyncNavigation: (request: number, controller: AbortController, from: RouteLocation, to: RouteLocation) => void, prepareViews: (location: RouteLocation) => PreparedViews | false, notFound?: RouteComponent, handlePopState: (event: PopStateEvent) => void, syncLocation: () => void, listenerController?: AbortController}} RouterInternal */

/** @type {WeakMap<object, RouterInternal>} */
export const routerInternals = new WeakMap();
