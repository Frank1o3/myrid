// @ts-check

import { onCleanup } from "./owner.js";
import { effect } from "./effect.js";

const BOOLEAN_ATTRIBUTES = new Set([
  "allowfullscreen",
  "async",
  "autofocus",
  "autoplay",
  "checked",
  "controls",
  "default",
  "defer",
  "disabled",
  "formnovalidate",
  "hidden",
  "inert",
  "ismap",
  "itemscope",
  "loop",
  "multiple",
  "muted",
  "nomodule",
  "novalidate",
  "open",
  "playsinline",
  "readonly",
  "required",
  "reversed",
  "selected",
]);
const PROPERTY_NAMES = new Map([
  ["class", "className"],
  ["for", "htmlFor"],
  ["tabindex", "tabIndex"],
  ["readonly", "readOnly"],
  ["autofocus", "autofocus"],
]);
const EVENT_PROPERTIES = new Map([
  ["onClick", "click"],
  ["onInput", "input"],
  ["onChange", "change"],
  ["onSubmit", "submit"],
  ["onFocus", "focus"],
  ["onBlur", "blur"],
  ["onKeyDown", "keydown"],
  ["onKeyUp", "keyup"],
]);
/** @type {WeakMap<Element, Map<string, EventListenerOrEventListenerObject>>} */
const activeEventProperties = new WeakMap();
const UNITLESS_STYLE = new Set([
  "animationIterationCount",
  "borderImageOutset",
  "borderImageSlice",
  "borderImageWidth",
  "boxFlex",
  "columnCount",
  "flex",
  "flexGrow",
  "flexShrink",
  "fontWeight",
  "gridArea",
  "gridColumn",
  "gridRow",
  "lineHeight",
  "opacity",
  "order",
  "orphans",
  "scale",
  "tabSize",
  "widows",
  "zIndex",
  "zoom",
]);

/** @typedef {((element: Element | null) => void) | {current: Element | null}} ElementRef */

/**
 * Apply a value with HTML, SVG, custom-element, form-control, and style semantics.
 * Dynamic values are expected to be called inside an owner or effect.
 *
 * @param {Element} element
 * @param {string} name
 * @param {unknown} value
 */
export function setProp(element, name, value) {
  const eventName = EVENT_PROPERTIES.get(name);
  if (eventName !== undefined) {
    setEventProperty(element, name, eventName, value);
    return;
  }
  if (name === "ref") {
    setRef(element, value);
    return;
  }
  if (name === "style") {
    setStyle(element, value);
    return;
  }
  const normalized = name === "className" ? "class" : name;
  const lower = normalized.toLowerCase();

  if (BOOLEAN_ATTRIBUTES.has(lower)) {
    const enabled = Boolean(value);
    const property = PROPERTY_NAMES.get(lower) ?? normalized;
    if (property in element) {
      /** @type {Record<string, unknown>} */ (/** @type {unknown} */ (element))[
        property
      ] = enabled;
    }
    if (enabled) element.setAttribute(normalized, "");
    else element.removeAttribute(normalized);
    return;
  }

  if (normalized === "value" && "value" in element) {
    const next = value === null || value === undefined ? "" : String(value);
    const control =
      /** @type {HTMLInputElement | HTMLTextAreaElement | HTMLSelectElement} */ (
        element
      );
    if (control.value !== next) control.value = next;
    return;
  }
  if (normalized === "checked" && "checked" in element) {
    /** @type {HTMLInputElement} */ (element).checked = Boolean(value);
    return;
  }

  if (normalized.startsWith("xlink:")) {
    if (value === null || value === undefined || value === false)
      element.removeAttributeNS(
        "http://www.w3.org/1999/xlink",
        normalized.slice(6),
      );
    else
      element.setAttributeNS(
        "http://www.w3.org/1999/xlink",
        normalized,
        String(value),
      );
    return;
  }
  if (normalized.startsWith("xml:")) {
    if (value === null || value === undefined || value === false)
      element.removeAttributeNS(
        "http://www.w3.org/XML/1998/namespace",
        normalized.slice(4),
      );
    else
      element.setAttributeNS(
        "http://www.w3.org/XML/1998/namespace",
        normalized,
        String(value),
      );
    return;
  }

  if (value === null || value === undefined) {
    element.removeAttribute(normalized);
    return;
  }
  if (
    typeof value === "boolean" &&
    !lower.startsWith("aria-") &&
    !lower.startsWith("data-")
  ) {
    if (value) element.setAttribute(normalized, "");
    else element.removeAttribute(normalized);
    return;
  }

  const property = PROPERTY_NAMES.get(lower) ?? normalized;
  if (element.localName.includes("-") && property in element) {
    /** @type {Record<string, unknown>} */ (/** @type {unknown} */ (element))[
      property
    ] = value;
    return;
  }
  if (
    typeof value !== "object" &&
    property in element &&
    !lower.startsWith("aria-") &&
    !lower.startsWith("data-")
  ) {
    try {
      /** @type {Record<string, unknown>} */ (/** @type {unknown} */ (element))[
        property
      ] = value;
      return;
    } catch {
      // Some host properties are read-only; their content attribute is the fallback.
    }
  }
  element.setAttribute(normalized, String(value));
}

/**
 * Apply a complete JSX property object reactively. Missing properties are
 * removed, values preserve object spread order, and event handlers are
 * replaced when their source expression changes.
 *
 * @param {Element} element
 * @param {() => Readonly<Record<string, unknown>>} getProps
 * @returns {() => void}
 */
export function applyProps(element, getProps) {
  if (!(element instanceof Element) || typeof getProps !== "function") {
    throw new TypeError("applyProps expects an Element and a props getter.");
  }
  let previous = new Set();
  return effect(() => {
    const props = getProps();
    if (props === null || typeof props !== "object" || Array.isArray(props)) {
      throw new TypeError("JSX spread properties must evaluate to an object.");
    }
    const next = new Set(Object.keys(props));
    for (const name of previous) {
      if (!next.has(name)) setProp(element, name, null);
    }
    for (const [name, value] of Object.entries(props)) {
      setProp(element, name, value);
    }
    previous = next;
  });
}

/** @param {Element} element @param {string} name @param {string} type @param {unknown} value */
function setEventProperty(element, name, type, value) {
  let bindings = activeEventProperties.get(element);
  const previous = bindings?.get(name);
  if (bindings !== undefined && previous !== undefined) {
    element.removeEventListener(type, previous);
    bindings.delete(name);
  }
  if (value === null || value === undefined) return;
  if (
    typeof value !== "function" &&
    !(typeof value === "object" && value !== null && "handleEvent" in value)
  ) {
    throw new TypeError(`JSX event property ${name} must be a listener or null.`);
  }
  if (bindings === undefined) {
    bindings = new Map();
    activeEventProperties.set(element, bindings);
  }
  const listener = /** @type {EventListenerOrEventListenerObject} */ (value);
  element.addEventListener(type, listener);
  bindings.set(name, listener);
  onCleanup(() => {
    if (bindings?.get(name) !== listener) return;
    element.removeEventListener(type, listener);
    bindings.delete(name);
  });
}

/** @param {Element} element @param {unknown} value */
function setRef(element, value) {
  if (value === null || value === undefined) return;
  if (typeof value === "function") {
    const callback = /** @type {(element: Element | null) => void} */ (value);
    callback(element);
    onCleanup(() => callback(null));
    return;
  }
  if (typeof value === "object" && "current" in value) {
    const ref = /** @type {{current: Element | null}} */ (value);
    ref.current = element;
    onCleanup(() => {
      if (ref.current === element) ref.current = null;
    });
    return;
  }
  throw new TypeError(
    "Myrid ref must be a callback or an object with a current property.",
  );
}

/** @param {Element} element @param {unknown} value */
function setStyle(element, value) {
  if (typeof value === "string" || value === null || value === undefined) {
    if (!("style" in element)) {
      if (value === null || value === undefined || value === "")
        element.removeAttribute("style");
      else element.setAttribute("style", value);
      return;
    }
    /** @type {HTMLElement | SVGElement} */ (
      /** @type {unknown} */ (element)
    ).style.cssText = value ?? "";
    return;
  }
  if (typeof value !== "object" || Array.isArray(value)) {
    throw new TypeError("Myrid style must be a CSS string, object, or null.");
  }
  if (!("style" in element))
    throw new TypeError("This element does not support inline styles.");
  const style = /** @type {HTMLElement | SVGElement} */ (
    /** @type {unknown} */ (element)
  ).style;
  const entries = Object.entries(
    /** @type {Record<string, unknown>} */ (value),
  );
  const nextNames = new Set(entries.map(([name]) => name));
  for (const name of [...style]) {
    const camelName = name.startsWith("--")
      ? name
      : name.replace(/-([a-z])/g, (_match, letter) => letter.toUpperCase());
    if (!nextNames.has(name) && !nextNames.has(camelName))
      style.removeProperty(name);
  }
  for (const [name, raw] of entries) {
    const cssName = name.startsWith("--")
      ? name
      : name.replace(/[A-Z]/g, (letter) => `-${letter.toLowerCase()}`);
    if (raw === null || raw === undefined || raw === false || raw === "") {
      style.removeProperty(cssName);
      continue;
    }
    const normalized =
      typeof raw === "number" &&
      raw !== 0 &&
      !name.startsWith("--") &&
      !UNITLESS_STYLE.has(name)
        ? `${raw}px`
        : String(raw);
    style.setProperty(cssName, normalized);
  }
}
