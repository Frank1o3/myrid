// @ts-check

/** @typedef {(location: RouteLocation) => Node} RouteComponent */
/** @typedef {{path: string, component?: RouteComponent, load?: () => Promise<RouteComponent>, segments: RouteSegment[], staticCount: number}} CompiledRoute */
/** @typedef {{parameter: string} | {value: string}} RouteSegment */
/** @typedef {import("../types/index.d.ts").RouteLocation} RouteLocation */
/** @typedef {{commit: () => void, rollback: () => void}} ViewTransition */
/** @typedef {(location: RouteLocation) => ViewTransition | false} ViewPreparer */
/** @typedef {{previous: RouteLocation, transitions: ViewTransition[]}} PreparedViews */
/** @typedef {{basePath: string, origin: string, views: Set<ViewPreparer>, routes: CompiledRoute[], loaded: Map<string, RouteComponent>, pending: Map<string, Promise<RouteComponent>>, initialization: {done: boolean, pending?: Promise<void>}, navigationState: {value: number}, loadRouteComponent: (route: CompiledRoute) => Promise<RouteComponent>, prepareViews: (location: RouteLocation) => PreparedViews | false, notFound?: RouteComponent, handlePopState: (event: PopStateEvent) => void, syncLocation: () => void, listenerController?: AbortController}} RouterInternal */

/** @type {WeakMap<object, RouterInternal>} */
export const routerInternals = new WeakMap();
