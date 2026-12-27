// @ts-check

import {
  effect,
  insert,
  listen,
  onCleanup,
  onMount,
  signal,
} from "@myrid/runtime";
import { Button } from "./actions.js";

/**
 * Accessible native modal dialog with Escape handling, focus containment, and focus restoration.
 * `open` may be a getter to make the dialog controlled by a signal.
 *
 * @param {{open?: boolean | (() => boolean), onOpenChange?: (open: boolean) => void, onClose?: () => void, title?: string, label?: string, children?: import("@myrid/runtime").MyridChildren, className?: string}} props
 * @returns {HTMLDialogElement}
 */
export function Dialog(props) {
  const dialog = document.createElement("dialog");
  dialog.className = props.className
    ? `myrid-dialog ${props.className}`
    : "myrid-dialog";
  dialog.setAttribute("role", "dialog");
  dialog.tabIndex = -1;
  if (props.title !== undefined) {
    const heading = document.createElement("h2");
    heading.id = createId("dialog-title");
    heading.className = "myrid-dialog__title";
    heading.textContent = props.title;
    dialog.setAttribute("aria-labelledby", heading.id);
    dialog.appendChild(heading);
  } else {
    dialog.setAttribute("aria-label", props.label ?? "Dialog");
  }

  const closeButton = Button({
    variant: "ghost",
    className: "myrid-dialog__close",
    ariaLabel: "Close dialog",
    children: "×",
    onClick: close,
  });
  dialog.appendChild(closeButton);
  if (props.children !== undefined) insert(dialog, () => props.children);

  const internalOpen = signal(
    typeof props.open === "function" ? props.open() : props.open === true,
  );
  /** @type {Element | null} */
  let returnFocus = null;
  let wasOpen = false;
  const isOpen = () =>
    typeof props.open === "function"
      ? props.open()
      : typeof props.open === "boolean"
        ? internalOpen.get()
        : internalOpen.get();

  function close() {
    if (typeof props.open !== "function") internalOpen.set(false);
    props.onOpenChange?.(false);
    props.onClose?.();
  }

  const sync = () => {
    const open = isOpen();
    if (open && !dialog.open && dialog.isConnected) {
      returnFocus = document.activeElement;
      if (typeof dialog.showModal === "function") dialog.showModal();
      else dialog.setAttribute("open", "");
      dialog.setAttribute("aria-modal", "true");
      queueMicrotask(() => {
        if (!dialog.open) return;
        const target = firstFocusable(dialog) ?? dialog;
        target.focus();
      });
      wasOpen = true;
    } else if (!open && dialog.open) {
      if (typeof dialog.close === "function") dialog.close();
      else dialog.removeAttribute("open");
      dialog.removeAttribute("aria-modal");
      restoreFocus();
    }
  };
  effect(sync);
  onMount(sync);
  listen(dialog, "cancel", (event) => {
    event.preventDefault();
    close();
  });
  listen(dialog, "click", (event) => {
    if (event.target === dialog) close();
  });
  listen(dialog, "keydown", (event) =>
    trapFocus(/** @type {KeyboardEvent} */ (event), dialog),
  );
  onCleanup(() => {
    if (dialog.open && typeof dialog.close === "function") dialog.close();
    restoreFocus();
  });
  return dialog;

  function restoreFocus() {
    if (!wasOpen) return;
    wasOpen = false;
    if (returnFocus?.isConnected)
      /** @type {HTMLElement} */ (returnFocus).focus();
    returnFocus = null;
  }
}

/** @param {HTMLDialogElement} dialog */
function firstFocusable(dialog) {
  return /** @type {HTMLElement | null} */ (
    dialog.querySelector(
      "button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex='-1'])",
    )
  );
}

/** @param {KeyboardEvent} event @param {HTMLDialogElement} dialog */
function trapFocus(event, dialog) {
  if (event.key !== "Tab") return;
  const focusable = [
    ...dialog.querySelectorAll(
      "button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex='-1'])",
    ),
  ].filter((item) => !item.hasAttribute("hidden"));
  if (focusable.length === 0) {
    event.preventDefault();
    dialog.focus();
    return;
  }
  const first = focusable[0];
  const last = focusable[focusable.length - 1];
  if (
    event.shiftKey &&
    (document.activeElement === first || document.activeElement === dialog)
  ) {
    event.preventDefault();
    /** @type {HTMLElement} */ (last).focus();
  } else if (!event.shiftKey && document.activeElement === last) {
    event.preventDefault();
    /** @type {HTMLElement} */ (first).focus();
  }
}

let nextId = 0;
/** @param {string} prefix */
function createId(prefix) {
  nextId += 1;
  return `myrid-${prefix}-${nextId}`;
}
