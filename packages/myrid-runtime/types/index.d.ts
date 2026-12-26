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

/** Create a reactive value. */
export declare function signal<T>(initialValue: T): Signal<T>;

/** Create a root or nested owner scope and synchronously run its setup callback. */
export declare function createOwner(callback: (owner: OwnerScope) => void): OwnerScope;

/** Run a callback immediately and whenever one of its signal reads changes. */
export declare function effect(callback: () => void): EffectDisposer;

/** Register cleanup work for the currently running effect or owner callback. */
export declare function onCleanup(cleanup: Cleanup): void;

/** Wrap a lazy child-rendering callback as opaque Myrid child content. */
export declare function createChildren(mountCallback: ChildMount): ChildContent;

/** Mount a component into a DOM target with an independent root owner scope. */
export declare function mount<P extends Record<string, any> = Record<string, never>>(
  component: Component<P>,
  target?: Element | null,
  props?: P,
): MountedApplication;

/** Render a component inside a new child owner scope and return its root DOM node. */
export declare function renderComponent<P extends Record<string, any> = Record<string, never>>(
  component: Component<P>,
  props?: P,
): Node;

/** Register an event listener owned by the currently active owner scope or effect. */
export declare function listen(
  target: EventTarget,
  type: string,
  listener: EventListenerOrEventListenerObject | null | undefined,
  options?: AddEventListenerOptions,
): void;

/** Directly update a DOM property or attribute on an element. */
export declare function setProp(element: Element, name: string, value: unknown): void;

/** Insert a reactive expression, DOM node, or lazy child content into a parent node. */
export declare function insert(parent: ParentNode, getter: () => unknown): void;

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
