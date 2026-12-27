// @ts-check

import { effect, insert, listen } from "@myrid/runtime";
import { Dialog } from "./dialog.js";
import { element } from "./dom.js";
import { Toast } from "./feedback.js";
import { FormField } from "./inputs.js";

/** @typedef {import("@myrid/runtime").MyridChildren} MyridChildren */

/** @param {{name: string, label: string, value?: string | (() => string), options: readonly {value: string, label: string, disabled?: boolean}[], onChange?: (value: string, event: Event) => void, required?: boolean, className?: string}} props */
export function RadioGroup(props) {
  const group = element("fieldset", {
    className: classes("myrid-radio-group", props.className),
  });
  group.appendChild(element("legend", {}, props.label));
  const name = props.name || createId("radio");
  /** @type {HTMLInputElement[]} */
  const inputs = [];
  for (const option of props.options) {
    const id = `${name}-${option.value}`;
    const input = /** @type {HTMLInputElement} */ (
      element("input", {
        type: "radio",
        name,
        id,
        value: option.value,
        checked:
          option.value ===
          (typeof props.value === "function" ? props.value() : props.value),
        disabled: option.disabled ?? false,
        required: props.required ?? false,
      })
    );
    listen(input, "change", (event) => {
      if (input.checked) {
        props.onChange?.(input.value, event);
        if (typeof props.value === "function") sync();
      }
    });
    inputs.push(input);
    const label = element("label", { for: id }, option.label);
    group.append(
      element("div", { className: "myrid-radio-group__option" }, input),
      label,
    );
  }
  const sync = () => {
    const selected = typeof props.value === "function" ? props.value() : props.value;
    for (const input of inputs) input.checked = input.value === selected;
  };
  if (typeof props.value === "function") effect(sync);
  return group;
}

/** @param {{label: string, value?: number | (() => number), min?: number, max?: number, step?: number, onChange?: (value: number, event: Event) => void, disabled?: boolean, className?: string}} props */
export function Slider(props) {
  const root = element("label", {
    className: classes("myrid-slider", props.className),
  });
  const label = element("span", {}, props.label);
  const input = /** @type {HTMLInputElement} */ (
    element("input", {
      type: "range",
      min: props.min ?? 0,
      max: props.max ?? 100,
      step: props.step ?? 1,
      disabled: props.disabled ?? false,
      "aria-label": props.label,
    })
  );
  const output = /** @type {HTMLOutputElement} */ (element("output", {}));
  const read = () =>
    typeof props.value === "function"
      ? props.value()
      : (props.value ?? props.min ?? 0);
  const sync = () => {
    input.value = String(read());
    output.value = input.value;
  };
  sync();
  if (typeof props.value === "function") effect(sync);
  listen(input, "input", (event) => {
    output.value = input.value;
    props.onChange?.(input.valueAsNumber, event);
  });
  root.append(label, input, output);
  return root;
}

/** Native datalist combobox with browser-provided keyboard and screen-reader behavior. @param {{label: string, options: readonly string[], value?: string | (() => string), onChange?: (value: string, event: Event) => void, disabled?: boolean, className?: string}} props */
export function Combobox(props) {
  const id = createId("combobox");
  const root = element("label", {
    className: classes("myrid-combobox", props.className),
  });
  root.appendChild(element("span", {}, props.label));
  const input = /** @type {HTMLInputElement} */ (
    element("input", {
      type: "text",
      role: "combobox",
      "aria-label": props.label,
      "aria-autocomplete": "list",
      list: id,
      disabled: props.disabled ?? false,
    })
  );
  const list = element("datalist", { id });
  for (const value of props.options)
    list.appendChild(element("option", { value }));
  root.append(input, list);
  const sync = () => {
    input.value =
      typeof props.value === "function" ? props.value() : (props.value ?? "");
  };
  sync();
  if (typeof props.value === "function") effect(sync);
  listen(input, "change", (event) => props.onChange?.(input.value, event));
  return root;
}

/** Native select configured as a keyboard-operable listbox. @param {{label: string, children?: MyridChildren, value?: string | (() => string), multiple?: boolean, size?: number, onChange?: (value: string | readonly string[], event: Event) => void, className?: string}} props */
export function Listbox(props) {
  const select = /** @type {HTMLSelectElement} */ (
    element("select", {
      className: classes("myrid-listbox", props.className),
      multiple: props.multiple ?? false,
      size: props.size ?? 5,
      "aria-label": props.label,
    })
  );
  if (props.children !== undefined) insert(select, () => props.children);
  const sync = () => {
    const value =
      typeof props.value === "function" ? props.value() : props.value;
    if (value !== undefined) select.value = value;
  };
  sync();
  if (typeof props.value === "function") effect(sync);
  listen(select, "change", (event) =>
    props.onChange?.(
      props.multiple
        ? [...select.selectedOptions].map((option) => option.value)
        : select.value,
      event,
    ),
  );
  return select;
}

/** @param {{items: readonly {label: string, href?: string}[], label?: string, className?: string}} props */
export function Breadcrumbs(props) {
  const nav = element("nav", {
    "aria-label": props.label ?? "Breadcrumb",
    className: classes("myrid-breadcrumbs", props.className),
  });
  const list = element("ol", {});
  props.items.forEach((item, index) => {
    const current = index === props.items.length - 1;
    const content =
      current || item.href === undefined
        ? element("span", current ? { "aria-current": "page" } : {}, item.label)
        : element("a", { href: item.href }, item.label);
    list.appendChild(element("li", {}, content));
  });
  nav.appendChild(list);
  return nav;
}

/** @param {{page: number, pages: number, onChange: (page: number) => void, label?: string, className?: string}} props */
export function Pagination(props) {
  const nav = element("nav", {
    "aria-label": props.label ?? "Pagination",
    className: classes("myrid-pagination", props.className),
  });
  /** @param {string} label @param {number} page @param {boolean} disabled @param {boolean} [current] */
  const makeButton = (label, page, disabled, current = false) => {
    const button = /** @type {HTMLButtonElement} */ (
      element(
        "button",
        {
          type: "button",
          disabled,
          "aria-label": label,
          ...(current ? { "aria-current": "page" } : {}),
        },
        label,
      )
    );
    listen(button, "click", () => props.onChange(page));
    return button;
  };
  nav.append(
    makeButton("Previous", props.page - 1, props.page <= 1),
    makeButton(String(props.page), props.page, true, true),
    makeButton("Next", props.page + 1, props.page >= props.pages),
  );
  return nav;
}

/** @param {{items: readonly {label: string, href: string, current?: boolean}[], label?: string, className?: string}} props */
export function NavigationMenu(props) {
  const nav = element("nav", {
    "aria-label": props.label ?? "Main navigation",
    className: classes("myrid-navigation-menu", props.className),
  });
  const list = element("ul", {});
  for (const item of props.items) {
    list.appendChild(
      element(
        "li",
        {},
        element(
          "a",
          {
            href: item.href,
            ...(item.current ? { "aria-current": "page" } : {}),
          },
          item.label,
        ),
      ),
    );
  }
  nav.appendChild(list);
  return nav;
}

/** Native disclosure popover. @param {{label: string, children?: MyridChildren, open?: boolean, onOpenChange?: (open: boolean) => void, className?: string}} props */
export function Popover(props) {
  const root = /** @type {HTMLDetailsElement} */ (
    element("details", {
      className: classes("myrid-popover", props.className),
      open: props.open ?? false,
    })
  );
  root.append(element("summary", {}, props.label));
  const content = element("div", { className: "myrid-popover__content" });
  if (props.children !== undefined) insert(content, () => props.children);
  root.appendChild(content);
  listen(root, "toggle", () => props.onOpenChange?.(root.open));
  return root;
}

/** Focusable tooltip trigger. @param {{label: string, children?: MyridChildren, className?: string}} props */
export function Tooltip(props) {
  const id = createId("tooltip");
  const root = element("span", {
    className: classes("myrid-tooltip", props.className),
    tabindex: 0,
  });
  const trigger = element("span", { className: "myrid-tooltip__trigger" });
  if (props.children !== undefined) insert(trigger, () => props.children);
  const tip = element(
    "span",
    { id, role: "tooltip", className: "myrid-tooltip__content", hidden: true },
    props.label,
  );
  root.setAttribute("aria-describedby", id);
  const show = () => {
    tip.hidden = false;
  };
  const hide = () => {
    tip.hidden = true;
  };
  listen(root, "focusin", show);
  listen(root, "focusout", (event) => {
    const next = /** @type {FocusEvent} */ (event).relatedTarget;
    if (!(next instanceof Node) || !root.contains(next)) hide();
  });
  listen(root, "pointerenter", show);
  listen(root, "pointerleave", hide);
  root.append(trigger, tip);
  return root;
}

/** Native modal dialog styled as a side sheet. @param {Parameters<typeof Dialog>[0]} props */
export function Sheet(props) {
  const dialog = Dialog({
    ...props,
    className: classes("myrid-sheet", props.className),
  });
  dialog.setAttribute("aria-modal", "true");
  return dialog;
}

/** Urgent modal alert using the same native focus-managed dialog behavior. @param {Parameters<typeof Dialog>[0]} props */
export function AlertDialog(props) {
  const dialog = Dialog(props);
  dialog.setAttribute("role", "alertdialog");
  return dialog;
}

/** @param {{label: string, items: readonly {label: string, onSelect: () => void, disabled?: boolean}[], className?: string}} props */
export function DropdownMenu(props) {
  const root = /** @type {HTMLDetailsElement} */ (
    element("details", {
      className: classes("myrid-dropdown-menu", props.className),
    })
  );
  root.appendChild(element("summary", { role: "button" }, props.label));
  const menu = element("div", {
    role: "menu",
    className: "myrid-dropdown-menu__items",
  });
  for (const item of props.items) {
    const button = /** @type {HTMLButtonElement} */ (
      element(
        "button",
        { type: "button", role: "menuitem", disabled: item.disabled ?? false },
        item.label,
      )
    );
    listen(button, "click", () => {
      item.onSelect();
      root.open = false;
    });
    menu.appendChild(button);
  }
  listen(root, "keydown", (event) => {
    if (/** @type {KeyboardEvent} */ (event).key === "Escape") {
      root.open = false;
      /** @type {HTMLElement | null} */ (root.querySelector("summary"))?.focus();
    }
  });
  root.appendChild(menu);
  return root;
}

/** @param {{label: string, items: readonly {label: string, onSelect: () => void, disabled?: boolean}[], children?: MyridChildren, className?: string}} props */
export function ContextMenu(props) {
  const root = element("div", {
    className: classes("myrid-context-menu", props.className),
    tabindex: 0,
  });
  if (props.children !== undefined) insert(root, () => props.children);
  const menu = element("div", {
    role: "menu",
    "aria-label": props.label,
    hidden: true,
  });
  for (const item of props.items) {
    const button = /** @type {HTMLButtonElement} */ (
      element(
        "button",
        { type: "button", role: "menuitem", disabled: item.disabled ?? false },
        item.label,
      )
    );
    listen(button, "click", () => {
      menu.hidden = true;
      item.onSelect();
      root.focus();
    });
    menu.appendChild(button);
  }
  /** @param {Event} event */
  const open = (event) => {
    event.preventDefault();
    menu.hidden = false;
    /** @type {HTMLButtonElement | null} */ (
      menu.querySelector("button:not([disabled])")
    )?.focus();
  };
  listen(root, "contextmenu", open);
  listen(document, "pointerdown", (event) => {
    if (event.target instanceof Node && !root.contains(event.target)) {
      menu.hidden = true;
    }
  });
  listen(root, "keydown", (event) => {
    const keyboard = /** @type {KeyboardEvent} */ (event);
    if (
      keyboard.key === "ContextMenu" ||
      (keyboard.shiftKey && keyboard.key === "F10")
    )
      open(event);
    else if (keyboard.key === "Escape") {
      menu.hidden = true;
      root.focus();
    }
  });
  root.appendChild(menu);
  return root;
}

/** @param {{items: readonly {label: string, onSelect: () => void, disabled?: boolean}[], label?: string, className?: string}} props */
export function Menubar(props) {
  const root = element("div", {
    role: "menubar",
    "aria-label": props.label ?? "Menu",
    className: classes("myrid-menubar", props.className),
  });
  /** @type {HTMLButtonElement[]} */
  const buttons = [];
  for (const item of props.items) {
    const button = /** @type {HTMLButtonElement} */ (
      element(
        "button",
        { type: "button", role: "menuitem", disabled: item.disabled ?? false },
        item.label,
      )
    );
    listen(button, "click", item.onSelect);
    listen(button, "keydown", (event) => {
      const key = /** @type {KeyboardEvent} */ (event).key;
      if (!["ArrowLeft", "ArrowRight", "Home", "End"].includes(key)) return;
      event.preventDefault();
      const enabled = buttons.filter((candidate) => !candidate.disabled);
      const index = enabled.indexOf(button);
      const targetIndex =
        key === "Home"
          ? 0
          : key === "End"
            ? enabled.length - 1
            : (index + (key === "ArrowRight" ? 1 : -1) + enabled.length) %
              enabled.length;
      for (const candidate of enabled) candidate.tabIndex = -1;
      const target = enabled[targetIndex];
      if (target !== undefined) {
        target.tabIndex = 0;
        target.focus();
      }
    });
    buttons.push(button);
    root.appendChild(button);
  }
  const firstEnabled = buttons.find((button) => !button.disabled);
  if (firstEnabled !== undefined) {
    for (const button of buttons) button.tabIndex = button === firstEnabled ? 0 : -1;
  }
  return root;
}

/** @param {{children?: MyridChildren, label: string, className?: string}} props */
export function ScrollArea(props) {
  const root = element("div", {
    role: "region",
    "aria-label": props.label,
    tabindex: 0,
    className: classes("myrid-scroll-area", props.className),
  });
  if (props.children !== undefined) insert(root, () => props.children);
  return root;
}

/** @param {{headers: readonly string[], rows: readonly (readonly MyridChildren[])[], caption?: string, className?: string}} props */
export function Table(props) {
  const table = element("table", {
    className: classes("myrid-table", props.className),
  });
  if (props.caption !== undefined)
    table.appendChild(element("caption", {}, props.caption));
  const head = element("thead", {});
  const headingRow = element("tr", {});
  for (const header of props.headers)
    headingRow.appendChild(element("th", { scope: "col" }, header));
  head.appendChild(headingRow);
  const body = element("tbody", {});
  for (const row of props.rows) {
    const tr = element("tr", {});
    for (const cell of row) {
      const td = element("td", {});
      if (cell !== undefined) insert(td, () => cell);
      tr.appendChild(td);
    }
    body.appendChild(tr);
  }
  table.append(head, body);
  return table;
}

/** @param {Parameters<typeof Toast>[0]} props */
export function Notification(props) {
  return Toast(props);
}

/** @param {Parameters<typeof FormField>[0]} props */
export function FormControl(props) {
  return FormField(props);
}

/** Semantic horizontal or vertical separator. @param {{orientation?: "horizontal" | "vertical", decorative?: boolean, className?: string}} [props] */
export function Separator(props = {}) {
  return /** @type {HTMLHRElement} */ (
    element("hr", {
      role: props.decorative ? "presentation" : "separator",
      "aria-orientation": props.orientation ?? "horizontal",
      className: classes("myrid-separator", props.className),
    })
  );
}

/** @param {...(string | undefined)} values */
function classes(...values) {
  return values.filter(Boolean).join(" ");
}
let nextId = 0;
/** @param {string} prefix */
function createId(prefix) {
  nextId += 1;
  return `myrid-${prefix}-${nextId}`;
}
