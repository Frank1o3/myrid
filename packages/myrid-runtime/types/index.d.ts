/** A callback run before an effect reruns and when it is disposed. */
export type Cleanup = () => void;

/** A callable that disconnects an effect and its owned effects. */
export type EffectDisposer = () => void;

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

/** Register cleanup work for the currently running effect. */
export declare function onCleanup(cleanup: Cleanup): void;
