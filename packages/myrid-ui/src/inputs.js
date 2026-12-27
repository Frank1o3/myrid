// @ts-check

import { effect, insert, listen } from "@myrid/runtime";
import { applyProps, element } from "./dom.js";

/** @param {import("../types/index.d.ts").InputProps} props */
export function Input(props = {}) {
  const input = document.createElement("input");
  input.type = props.type ?? "text";
  input.className = classes("myrid-input", props.className);
  applyProps(input, props, new Set(["type", "className", "onInput"]));
  listen(input, "input", props.onInput);
  return input;
}

/** @param {import("../types/index.d.ts").InputProps} props */
export function Textarea(props = {}) {
  const textarea = document.createElement("textarea");
  textarea.className = classes("myrid-textarea", props.className);
  applyProps(textarea, props, new Set(["type", "className", "onInput"]));
  listen(textarea, "input", props.onInput);
  return textarea;
}

/** @param {import("../types/index.d.ts").SelectProps} props */
export function Select(props = {}) {
  const select = document.createElement("select");
  select.className = classes("myrid-select", props.className);
  applyProps(select, props, new Set(["children", "className", "onChange"]));
  if (props.children !== undefined) insert(select, () => props.children);
  listen(select, "change", props.onChange);
  return select;
}

/** @param {import("../types/index.d.ts").InputProps} props */
export function Checkbox(props = {}) {
  const input = document.createElement("input");
  input.type = "checkbox";
  input.className = classes("myrid-checkbox", props.className);
  applyProps(
    input,
    props,
    new Set(["type", "className", "onChange", "onInput"]),
  );
  listen(input, "change", props.onChange ?? props.onInput);
  return input;
}

/** @param {{checked?: boolean | (() => boolean), disabled?: boolean, label: string, onChange?: (checked: boolean, event: MouseEvent) => void, id?: string, className?: string}} props */
export function Switch(props) {
  const toggle = document.createElement("button");
  toggle.type = "button";
  toggle.className = classes("myrid-switch", props.className);
  toggle.setAttribute("role", "switch");
  toggle.setAttribute("aria-label", props.label);
  const isChecked = () =>
    typeof props.checked === "function"
      ? props.checked()
      : props.checked === true;
  const update = () => {
    toggle.setAttribute("aria-checked", String(isChecked()));
    toggle.toggleAttribute("data-checked", isChecked());
  };
  update();
  if (typeof props.checked === "function") {
    effect(update);
  }
  if (props.id !== undefined) toggle.id = props.id;
  toggle.disabled = props.disabled ?? false;
  listen(toggle, "click", (event) =>
    props.onChange?.(!isChecked(), /** @type {MouseEvent} */ (event)),
  );
  return toggle;
}

/** @param {{id?: string, label: string, description?: string, error?: string, children?: import("@myrid/runtime").MyridChildren, className?: string}} props */
export function FormField(props) {
  const root = element("div", {
    className: classes("myrid-field", props.className),
  });
  const controlId = props.id ?? createId("field");
  const label = element(
    "label",
    { className: "myrid-field__label", for: controlId },
    props.label,
  );
  root.appendChild(label);
  if (props.children !== undefined) insert(root, () => props.children);
  const describedBy = [];
  if (props.description !== undefined) {
    const description = element(
      "div",
      { id: `${controlId}-description`, className: "myrid-field__description" },
      props.description,
    );
    root.appendChild(description);
    describedBy.push(description.id);
  }
  if (props.error !== undefined) {
    const error = element(
      "div",
      {
        id: `${controlId}-error`,
        className: "myrid-field__error",
        role: "alert",
      },
      props.error,
    );
    root.appendChild(error);
    describedBy.push(error.id);
  }
  const control = root.querySelector("input, textarea, select, button");
  if (control !== null) {
    if (!control.id) control.id = controlId;
    label.setAttribute("for", control.id);
    if (props.error !== undefined) control.setAttribute("aria-invalid", "true");
    if (describedBy.length > 0) {
      const existing = control.getAttribute("aria-describedby");
      control.setAttribute(
        "aria-describedby",
        [existing, ...describedBy].filter(Boolean).join(" "),
      );
    }
  }
  return root;
}

/** @param {string} base @param {string | undefined} extra */
function classes(base, extra) {
  return extra ? `${base} ${extra}` : base;
}

let nextId = 0;
/** @param {string} prefix */
function createId(prefix) {
  nextId += 1;
  return `myrid-${prefix}-${nextId}`;
}
