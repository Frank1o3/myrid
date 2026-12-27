// @ts-check

import { signal, effect, insert, listen } from "@myrid/runtime";
import { element } from "./dom.js";

/** @param {{children?: import("@myrid/runtime").MyridChildren, className?: string, title?: string}} props */
export function Card(props) {
  const card = element("section", {
    className: classes("myrid-card", props.className),
  });
  if (props.title !== undefined)
    card.appendChild(
      element("h2", { className: "myrid-card__title" }, props.title),
    );
  if (props.children !== undefined) insert(card, () => props.children);
  return card;
}

/** @param {{children?: import("@myrid/runtime").MyridChildren, tone?: "neutral" | "success" | "warning" | "danger", className?: string}} props */
export function Badge(props = {}) {
  const badge = element("span", {
    className: classes(
      "myrid-badge",
      `myrid-badge--${props.tone ?? "neutral"}`,
      props.className,
    ),
  });
  if (props.children !== undefined) insert(badge, () => props.children);
  return badge;
}

/** @param {{src?: string, name: string, size?: number, className?: string}} props */
export function Avatar(props) {
  const root = element("span", {
    className: classes("myrid-avatar", props.className),
    role: "img",
    "aria-label": props.name,
    style:
      props.size === undefined
        ? undefined
        : { width: props.size, height: props.size },
  });
  if (props.src !== undefined) {
    const image = element("img", {
      src: props.src,
      alt: "",
      "aria-hidden": true,
    });
    root.appendChild(image);
  } else {
    const initials = props.name
      .trim()
      .split(/\s+/)
      .slice(0, 2)
      .map((part) => part[0]?.toUpperCase())
      .join("");
    root.textContent = initials || "?";
  }
  return root;
}

/** @param {{title: string, open?: boolean | (() => boolean), onOpenChange?: (open: boolean) => void, children?: import("@myrid/runtime").MyridChildren, className?: string}} props */
export function Accordion(props) {
  const wrapper = element("section", {
    className: classes("myrid-accordion", props.className),
  });
  const button = element(
    "button",
    { type: "button", className: "myrid-accordion__trigger" },
    props.title,
  );
  const panel = element("div", { className: "myrid-accordion__panel" });
  const open = signal(
    typeof props.open === "function" ? props.open() : props.open === true,
  );
  const panelId = createId("accordion");
  button.setAttribute("aria-controls", panelId);
  panel.id = panelId;
  panel.hidden = !open.get();
  button.setAttribute("aria-expanded", String(open.get()));
  if (props.children !== undefined) insert(panel, () => props.children);
  listen(button, "click", () => {
    const next = !open.get();
    if (typeof props.open !== "function") open.set(next);
    props.onOpenChange?.(next);
  });
  const openSource = props.open;
  if (typeof openSource === "function") {
    effect(() => {
      const expanded = openSource();
      button.setAttribute("aria-expanded", String(expanded));
      panel.hidden = !expanded;
    });
  } else {
    effect(() => {
      const expanded = open.get();
      button.setAttribute("aria-expanded", String(expanded));
      panel.hidden = !expanded;
    });
  }
  wrapper.append(button, panel);
  return wrapper;
}

/** @param {{items: readonly {id: string, label: string, content: import("@myrid/runtime").MyridChildren, disabled?: boolean}[], selected?: string, onChange?: (id: string) => void, label?: string, className?: string}} props */
export function Tabs(props) {
  if (props.items.length === 0)
    throw new TypeError("Tabs requires at least one item.");
  const root = element("div", {
    className: classes("myrid-tabs", props.className),
  });
  const tablist = element("div", {
    role: "tablist",
    "aria-label": props.label ?? "Tabs",
  });
  const panels = element("div", { className: "myrid-tabs__panels" });
  const current = signal(
    props.items.some((item) => item.id === props.selected && !item.disabled)
      ? /** @type {string} */ (props.selected)
      : /** @type {string} */ (
          props.items.find((item) => !item.disabled)?.id ?? props.items[0].id
        ),
  );
  /** @type {Array<{item: (typeof props.items)[number], tab: HTMLButtonElement, panel: HTMLDivElement}>} */
  const tabs = [];
  for (const item of props.items) {
    const tab = /** @type {HTMLButtonElement} */ (
      element(
        "button",
        {
          type: "button",
          role: "tab",
          id: `${item.id}-tab`,
          disabled: item.disabled ?? false,
        },
        item.label,
      )
    );
    const panel = /** @type {HTMLDivElement} */ (
      element("div", { role: "tabpanel", id: `${item.id}-panel`, tabindex: 0 })
    );
    tab.setAttribute("aria-controls", panel.id);
    panel.setAttribute("aria-labelledby", tab.id);
    insert(panel, () => item.content);
    listen(tab, "click", () => select(item.id, tab));
    listen(tab, "keydown", (event) =>
      handleTabKey(/** @type {KeyboardEvent} */ (event), tab),
    );
    tabs.push({ item, tab, panel });
    tablist.appendChild(tab);
    panels.appendChild(panel);
  }
  function update() {
    for (const { item, tab, panel } of tabs) {
      const selected = item.id === current.get();
      tab.setAttribute("aria-selected", String(selected));
      tab.tabIndex = selected ? 0 : -1;
      panel.hidden = !selected;
    }
  }
  /** @param {string} id @param {HTMLButtonElement} [focusTarget] */
  function select(id, focusTarget) {
    const item = props.items.find((entry) => entry.id === id);
    if (item === undefined || item.disabled) return;
    current.set(id);
    props.onChange?.(id);
    focusTarget?.focus();
  }
  /** @param {KeyboardEvent} event @param {HTMLButtonElement} active */
  function handleTabKey(event, active) {
    if (!["ArrowLeft", "ArrowRight", "Home", "End"].includes(event.key)) return;
    event.preventDefault();
    const enabled = tabs.filter(({ item }) => !item.disabled);
    const index = enabled.findIndex(({ tab }) => tab === active);
    const next =
      event.key === "Home"
        ? 0
        : event.key === "End"
          ? enabled.length - 1
          : (index + (event.key === "ArrowRight" ? 1 : -1) + enabled.length) %
            enabled.length;
    const nextTab = enabled[next];
    if (nextTab !== undefined) select(nextTab.item.id, nextTab.tab);
  }
  effect(update);
  root.append(tablist, panels);
  return root;
}

let nextId = 0;
/** @param {string} prefix */
function createId(prefix) {
  nextId += 1;
  return `myrid-${prefix}-${nextId}`;
}

/** @param {...(string | undefined)} values */
function classes(...values) {
  return values
    .filter((value) => value !== undefined && value.length > 0)
    .join(" ");
}
