/// <reference path="./jsx.d.ts" />
/// <reference path="./assets.d.ts" />

/** A callback run before an effect reruns and when it is disposed. */
export type Cleanup = () => void;

/** A callable that disconnects an effect and its owned effects. */
export type EffectDisposer = () => void;

/** A callback that mounts child DOM nodes into a provided parent node. */
export type ChildMount = (parent: ParentNode) => void;

/** Opaque lazy child content created by the Myrid compiler or `createChildren`. */
export interface ChildContent {
  readonly [key: symbol]: ChildMount;
}

/**
 * TypeScript JSX type for a component's `children` property.
 * At runtime, Myrid passes an opaque lazy `ChildContent` callback for JSX children.
 */
export type MyridChildren =
  | ChildContent
  | Node
  | string
  | number
  | boolean
  | null
  | undefined
  | readonly MyridChildren[];

/** A function component returning a single DOM node. */
export type Component<P = Record<string, unknown>> = (props: P) => Node;

/** A mounted Myrid application whose owner-managed resources can be released. */
export interface MountedApplication {
  /** Dispose the application and remove its generated DOM. Repeated calls are safe. */
  dispose(): void;
}

/** A deterministic scope for effects, nested scopes, cleanups, and event listeners. */
export interface OwnerScope {
  /** Run work with this scope as the owner of effects and nested scopes it creates. */
  run(callback: () => void): void;
  /** Register a cleanup callback to run once when this scope is disposed. */
  onCleanup(cleanup: Cleanup): void;
  /** Register an event listener that is removed when this scope is disposed. */
  listen(
    target: EventTarget,
    type: string,
    listener: EventListenerOrEventListenerObject,
    options?: AddEventListenerOptions,
  ): void;
  /** Abort listeners, dispose children, then run cleanup callbacks. Safe to repeat. */
  dispose(): void;
}

/** A reactive value with explicit read and write operations. */
export interface Signal<T> {
  /** Read the current value and subscribe the running effect, if any. */
  get(): T;
  /** Replace the value and synchronously notify subscribers when it changes. */
  set(value: T): void;
  /** Derive and store a new value from the current value. */
  update(updater: (current: T) => T): void;
}

/** Signal-backed reducer state using the runtime's existing update machinery. */
export interface ReducerState<State, Action> extends Signal<State> {
  dispatch(action: Action): void;
}

/** A lazily calculated reactive value. */
export interface Computed<T> {
  /** Read the current derived value and subscribe the running effect. */
  get(): T;
  /** Release dependency subscriptions before its owner is disposed. */
  dispose(): void;
}

/** Scheduling phase for subsequent effect updates. Initial execution is synchronous. */
export type EffectPhase = "sync" | "microtask" | "layout" | "post";

/** Effect scheduling options. `sync` is the default. */
export interface EffectOptions {
  readonly phase?: EffectPhase;
}

/** Create a reactive value. */
export declare function signal<T>(initialValue: T): Signal<T>;

/** Create a dependency-tracked derived value that recalculates only when read or invalidated. */
export declare function computed<T>(calculate: () => T): Computed<T>;

/** Run multiple writes as one update wave and return the callback result. */
export declare function batch<T>(callback: () => T): T;

/** Run a callback without subscribing the current effect to its reads. */
export declare function untrack<T>(callback: () => T): T;

/** Create reducer-style state without introducing a separate store abstraction. */
export declare function createReducer<State, Action>(
  initialState: State,
  reducer: (state: State, action: Action) => State,
): ReducerState<State, Action>;

/** Create a root or nested owner scope and synchronously run its setup callback. */
export declare function createOwner(
  callback: (owner: OwnerScope) => void,
): OwnerScope;

/** Run a callback immediately and whenever one of its signal reads changes. */
export declare function effect(
  callback: () => void,
  options?: EffectOptions,
): EffectDisposer;

/** Register cleanup work for the currently running effect or owner callback. */
export declare function onCleanup(cleanup: Cleanup): void;

/** Run after synchronous component setup and dispose its returned cleanup with the owner. */
export declare function onMount(callback: () => void | Cleanup): void;

/** A typed context definition with a fallback value. */
export interface Context<T> {
  readonly id: symbol;
  readonly defaultValue: T;
}

/** Define context that resolves through the active owner chain. */
export declare function createContext<T>(defaultValue: T): Context<T>;

/** Read the nearest provided value, or the context default. */
export declare function useContext<T>(context: Context<T>): T;

/** Render an owned subtree beneath a context value. */
export declare function withContext<T, V>(
  context: Context<V>,
  value: V,
  render: () => T,
): T;

/** Wrap a lazy child-rendering callback as opaque Myrid child content. */
export declare function createChildren(mountCallback: ChildMount): ChildContent;

/** Mount a component into a DOM target with an independent root owner scope. */
export declare function mount<
  P extends Record<string, any> = Record<string, never>,
>(
  component: Component<P>,
  target?: Element | null,
  props?: P,
): MountedApplication;

/** Render a component inside a new child owner scope and return its root DOM node. */
export declare function renderComponent<
  P extends Record<string, any> = Record<string, never>,
>(component: Component<P>, props?: P): Node;

/** Register an event listener owned by the currently active owner scope or effect. */
export declare function listen(
  target: EventTarget,
  type: string,
  listener: EventListenerOrEventListenerObject | null | undefined,
  options?: AddEventListenerOptions,
): void;

/** Directly update a DOM property or attribute on an element. */
export declare function setProp(
  element: Element,
  name: string,
  value: unknown,
): void;

/** Apply a reactive JSX property object, including spread-attribute removal and event updates. */
export declare function applyProps(
  element: Element,
  getProps: () => Readonly<Record<string, unknown>>,
): EffectDisposer;

/** Insert a reactive expression, DOM node, or lazy child content into a parent node. */
export declare function insert(parent: ParentNode, getter: () => unknown): void;

/** Render the children supplied to a component into a multi-root fragment. */
export declare function Fragment(props: {
  children?: MyridChildren;
}): DocumentFragment;

/** Render children at another DOM target while retaining their current owner. */
export declare function Portal(props: {
  target: Element | ShadowRoot;
  children?: MyridChildren;
}): Comment;

/** Contain synchronous render and effect errors and render a local fallback. */
export declare function ErrorBoundary(props: {
  children?: MyridChildren;
  fallback?: Node | ((error: unknown, reset: () => void) => Node);
  onError?: (error: unknown) => void;
  className?: string;
}): HTMLDivElement;

/** Render one resource's pending, success, error, and cancellation states locally. */
export declare function ResourceBoundary<T>(props: {
  resource: Resource<T>;
  pending?: MyridChildren;
  children?: MyridChildren;
  render?: (data: T, state: ResourceState<T>) => MyridChildren;
  error?: (error: unknown, retry: () => void, data?: T) => MyridChildren;
  cancelled?: (reason: unknown, retry: () => void, data?: T) => MyridChildren;
  className?: string;
}): HTMLDivElement;

/** Stable-key DOM list reconciliation with reactive item and index accessors. */
export declare function keyed<T, K>(
  parent: ParentNode,
  getItems: () => readonly T[],
  getKey: (item: T, index: number) => K,
  renderItem: (item: () => T, index: () => number) => Node,
): EffectDisposer;

/** Reactive state exposed by an asynchronous resource. */
export type ResourceState<T> =
  | {
      readonly status: "pending";
      readonly data?: T;
      readonly refreshing: boolean;
    }
  | {
      readonly status: "success";
      readonly data: T;
      readonly refreshing: boolean;
    }
  | {
      readonly status: "error";
      readonly error: unknown;
      readonly data?: T;
      readonly refreshing: false;
    }
  | {
      readonly status: "cancelled";
      readonly reason?: unknown;
      readonly data?: T;
      readonly refreshing: false;
    };

/** Owner-aware async value with refresh, cancellation, stale-data, timeout, and retry support. */
export interface Resource<T> {
  state(): ResourceState<T>;
  data(): T | undefined;
  loading(): boolean;
  error(): unknown;
  refetch(): void;
  cancel(reason?: unknown): void;
  dispose(): void;
}

/** Create a reactive async resource. Request results are guarded against stale completion. */
export declare function resource<K, T>(
  source: () => K,
  fetcher: (
    key: K,
    context: { signal: AbortSignal; attempt: number },
  ) => T | Promise<T>,
  options?: {
    keepPreviousData?: boolean;
    timeoutMs?: number;
    retries?: number;
    retryDelayMs?: number;
  },
): Resource<T>;

/** A resource fetch exceeded its timeout. */
export declare class ResourceTimeoutError extends Error {
  constructor(timeoutMs: number);
}

export type DeliveryMode = "adaptive" | "eager" | "progressive";

/** Decide whether idle preloading is suitable for the supplied browser conditions. */
export declare function shouldPreloadModules(
  mode: DeliveryMode,
  environment?: {
    online?: boolean;
    connection?: {
      effectiveType?: string;
      rtt?: number;
      downlink?: number;
      saveData?: boolean;
    };
  },
): boolean;

/** Schedule deduplicated native module and stylesheet preloads during idle time. */
export declare function scheduleModulePreloads(
  modules: readonly string[],
  stylesheets: readonly string[],
  mode?: DeliveryMode,
): void;

/** Load stylesheets and a native dynamic module together; resolves only after both are ready. */
export declare function loadModuleWithStyles<T>(
  stylesheets: readonly string[],
  loadModule: () => Promise<T>,
): Promise<T>;
