// @ts-check

import { insert, listen } from "@myrid/runtime";
import { applyProps, element } from "./dom.js";

/** @typedef {import("../types/index.d.ts").ActionProps} ActionProps */

/** @param {ActionProps} props @returns {HTMLButtonElement} */
export function Button(props = {}) {
  const button = document.createElement("button");
  button.type = props.type ?? "button";
  button.className = classes(
    "myrid-button",
    `myrid-button--${props.variant ?? "primary"}`,
    `myrid-button--${props.size ?? "md"}`,
    props.className,
  );
  if (props.children !== undefined) applyChildren(button, props.children);
  applyProps(
    button,
    props,
    new Set([
      "type",
      "variant",
      "size",
      "className",
      "children",
      "onClick",
      "ariaLabel",
      "icon",
      "label",
    ]),
  );
  if (props.ariaLabel !== undefined)
    button.setAttribute("aria-label", props.ariaLabel);
  listen(
    button,
    "click",
    /** @type {EventListener | undefined} */ (props.onClick),
  );
  return button;
}

/** @param {ActionProps & {icon: import("@myrid/runtime").MyridChildren}} props */
export function IconButton(props) {
  return Button({
    ...props,
    children: props.icon,
    ariaLabel: props.ariaLabel ?? props.label,
  });
}

/** @param {{children?: import("@myrid/runtime").MyridChildren, label?: string, className?: string}} props */
export function ButtonGroup(props) {
  const group = element("div", {
    className: classes("myrid-button-group", props.className),
    role: "group",
    "aria-label": props.label,
  });
  if (props.children !== undefined) applyChildren(group, props.children);
  return group;
}

/** @param {Element} target @param {import("@myrid/runtime").MyridChildren} children */
function applyChildren(target, children) {
  insert(target, () => children);
}

/** @param {...(string | undefined)} values */
function classes(...values) {
  return values
    .filter((value) => value !== undefined && value.length > 0)
    .join(" ");
}
