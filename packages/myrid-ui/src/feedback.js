// @ts-check

import { insert, onCleanup } from "@myrid/runtime";
import { Button } from "./actions.js";
import { element } from "./dom.js";

/** @param {{label?: string, size?: number, className?: string}} props */
export function Spinner(props = {}) {
  const spinner = element("span", {
    className: classes("myrid-spinner", props.className),
    role: "status",
    "aria-label": props.label ?? "Loading",
    style:
      props.size === undefined
        ? undefined
        : { width: props.size, height: props.size },
  });
  return spinner;
}

/** @param {{width?: string | number, height?: string | number, className?: string, circle?: boolean}} props */
export function Skeleton(props = {}) {
  return element("span", {
    className: classes(
      "myrid-skeleton",
      props.circle ? "myrid-skeleton--circle" : undefined,
      props.className,
    ),
    "aria-hidden": true,
    style: { width: props.width, height: props.height },
  });
}

/** @param {{value?: number, max?: number, label?: string, indeterminate?: boolean, className?: string}} props */
export function Progress(props = {}) {
  const progress = document.createElement("div");
  progress.className = classes("myrid-progress", props.className);
  progress.setAttribute("role", "progressbar");
  progress.setAttribute("aria-label", props.label ?? "Progress");
  progress.setAttribute("aria-valuemin", "0");
  if (props.indeterminate !== true) {
    const max = Math.max(1, props.max ?? 100);
    const value = Math.min(max, Math.max(0, props.value ?? 0));
    progress.setAttribute("aria-valuemax", String(max));
    progress.setAttribute("aria-valuenow", String(value));
    const fill = element("span", {
      className: "myrid-progress__fill",
      style: { width: `${(value / max) * 100}%` },
    });
    progress.appendChild(fill);
  } else {
    progress.setAttribute("aria-valuetext", props.label ?? "Loading");
    progress.setAttribute("data-indeterminate", "");
  }
  return progress;
}

/** @param {{children?: import("@myrid/runtime").MyridChildren, label?: string, className?: string}} props */
export function LoadingOverlay(props) {
  const root = element("div", {
    className: classes("myrid-loading-overlay", props.className),
    "aria-busy": true,
  });
  root.appendChild(Spinner({ label: props.label }));
  if (props.children !== undefined) {
    insert(root, () => props.children);
  }
  return root;
}

/** @param {{title?: string, description?: string, children?: import("@myrid/runtime").MyridChildren, className?: string}} props */
export function EmptyState(props) {
  const root = element("section", {
    className: classes("myrid-empty-state", props.className),
    role: "status",
  });
  if (props.title !== undefined)
    root.appendChild(element("h2", {}, props.title));
  if (props.description !== undefined)
    root.appendChild(element("p", {}, props.description));
  if (props.children !== undefined) insert(root, () => props.children);
  return root;
}

/** @param {{title?: string, description?: string, retryLabel?: string, onRetry?: () => void, className?: string}} props */
export function ErrorState(props) {
  const root = element("section", {
    className: classes("myrid-error-state", props.className),
    role: "alert",
  });
  if (props.title !== undefined)
    root.appendChild(element("h2", {}, props.title));
  if (props.description !== undefined)
    root.appendChild(element("p", {}, props.description));
  if (props.onRetry !== undefined)
    root.appendChild(
      Button({
        variant: "secondary",
        onClick: props.onRetry,
        children: props.retryLabel ?? "Try again",
      }),
    );
  return root;
}

/** @param {{message: string, durationMs?: number, onClose?: () => void, label?: string, className?: string}} props */
export function Toast(props) {
  const toast = element(
    "div",
    {
      className: classes("myrid-toast", props.className),
      role: "status",
      "aria-live": props.label === "urgent" ? "assertive" : "polite",
    },
    props.message,
  );
  if (props.durationMs !== undefined && props.durationMs > 0) {
    const timer = setTimeout(() => props.onClose?.(), props.durationMs);
    onCleanup(() => clearTimeout(timer));
  }
  return toast;
}

/** @param {...(string | undefined)} values */
function classes(...values) {
  return values
    .filter((value) => value !== undefined && value.length > 0)
    .join(" ");
}
