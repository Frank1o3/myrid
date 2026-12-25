/** A callback run before an effect reruns and when it is disposed. */
export type Cleanup = () => void;

/** A callable that disconnects an effect and its owned effects. */
export type EffectDisposer = () => void;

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

/** Run a callback immediately and whenever one of its signal reads changes. */
export declare function effect(callback: () => void): EffectDisposer;

/** Register cleanup work for the currently running effect. */
export declare function onCleanup(cleanup: Cleanup): void;
