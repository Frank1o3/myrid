// @ts-check

/**
 * Update a DOM property or attribute directly without rebuilding the element.
 *
 * @param {Element} element
 * @param {string} name
 * @param {unknown} value
 */
export function setProp(element, name, value) {
  if (name === "value") {
    const next = value === null || value === undefined ? "" : String(value);
    const control = /** @type {HTMLInputElement} */ (element);
    if (control.value !== next) {
      control.value = next;
    }
    return;
  }
  if (name === "checked") {
    /** @type {HTMLInputElement} */ (element).checked = Boolean(value);
    return;
  }
  if (
    name === "disabled" ||
    name === "hidden" ||
    name === "required" ||
    name === "multiple" ||
    name === "selected" ||
    name === "readOnly"
  ) {
    const enabled = Boolean(value);
    const attributeName = name === "readOnly" ? "readonly" : name;
    if (name in element) {
      /** @type {Record<string, unknown>} */ (/** @type {unknown} */ (element))[name] = enabled;
    }
    if (enabled) {
      element.setAttribute(attributeName, "");
    } else {
      element.removeAttribute(attributeName);
    }
    return;
  }
  if (value === null || value === undefined || value === false) {
    element.removeAttribute(name);
    return;
  }
  if (value === true) {
    element.setAttribute(name, "");
    return;
  }
  element.setAttribute(name, String(value));
}
