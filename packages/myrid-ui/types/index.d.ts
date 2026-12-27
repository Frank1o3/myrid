import type { MyridChildren } from "@myrid/runtime";

/** Common safe DOM properties accepted by UI primitives. */
export interface ElementProps {
  readonly id?: string;
  readonly className?: string;
  readonly title?: string;
  readonly role?: string;
  readonly "aria-label"?: string;
  readonly "aria-describedby"?: string;
  readonly "aria-labelledby"?: string;
  readonly "aria-live"?: "off" | "polite" | "assertive";
  readonly "aria-hidden"?: boolean | "true" | "false";
  readonly "aria-busy"?: boolean | "true" | "false";
  readonly "aria-valuenow"?: number | string;
  readonly "aria-valuemin"?: number | string;
  readonly "aria-valuemax"?: number | string;
  readonly "aria-valuetext"?: string;
  readonly src?: string;
  readonly alt?: string;
  readonly type?: string;
  readonly for?: string;
  readonly tabindex?: number;
  readonly name?: string;
  readonly disabled?: boolean;
  readonly hidden?: boolean;
  readonly style?:
    | string
    | Readonly<Record<string, string | number | boolean | null | undefined>>;
  readonly children?: MyridChildren;
  readonly onClick?: (event: MouseEvent) => void;
  readonly onInput?: (event: Event) => void;
  readonly onChange?: (event: Event) => void;
  readonly onSubmit?: (event: SubmitEvent) => void;
}

/** Button style variants and sizes. */
export interface ActionProps extends ElementProps {
  readonly type?: "button" | "submit" | "reset";
  readonly variant?: "primary" | "secondary" | "ghost" | "danger";
  readonly size?: "sm" | "md" | "lg";
  readonly ariaLabel?: string;
  readonly label?: string;
  readonly icon?: MyridChildren;
}

/** Native text-like input props. */
export interface InputProps extends ElementProps {
  readonly type?: string;
  readonly name?: string;
  readonly value?:
    string | number | boolean | (() => string | number | boolean);
  readonly checked?: boolean | (() => boolean);
  readonly placeholder?: string;
  readonly required?: boolean;
  readonly readOnly?: boolean;
  readonly autoComplete?: string;
}

/** Native select with reactive properties and Myrid children. */
export interface SelectProps extends ElementProps {
  readonly name?: string;
  readonly value?: string | (() => string);
  readonly required?: boolean;
}

export declare function Button(props?: ActionProps): HTMLButtonElement;
export declare function IconButton(
  props: ActionProps & {
    icon: MyridChildren;
    ariaLabel?: string;
    label?: string;
  },
): HTMLButtonElement;
export declare function ButtonGroup(props: {
  children?: MyridChildren;
  label?: string;
  className?: string;
}): HTMLDivElement;
export declare function Input(props?: InputProps): HTMLInputElement;
export declare function Textarea(props?: InputProps): HTMLTextAreaElement;
export declare function Select(props?: SelectProps): HTMLSelectElement;
export declare function Checkbox(props?: InputProps): HTMLInputElement;
export declare function Switch(props: {
  checked?: boolean | (() => boolean);
  disabled?: boolean;
  label: string;
  onChange?: (checked: boolean, event: MouseEvent) => void;
  id?: string;
  className?: string;
}): HTMLButtonElement;

/** Label, description, and error region for a form control. */
export declare function FormField(props: {
  id?: string;
  label: string;
  description?: string;
  error?: string;
  children?: MyridChildren;
  className?: string;
}): HTMLElement;

export declare function Form(props: {
  onSubmit: (form: HTMLFormElement, event: SubmitEvent) => void | Promise<void>;
  onError?: (error: unknown) => void;
  children?: MyridChildren;
  className?: string;
}): HTMLFormElement;

export declare function Dialog(props: {
  open?: boolean | (() => boolean);
  onOpenChange?: (open: boolean) => void;
  onClose?: () => void;
  title?: string;
  label?: string;
  children?: MyridChildren;
  className?: string;
}): HTMLDialogElement;

export declare function Accordion(props: {
  title: string;
  open?: boolean | (() => boolean);
  onOpenChange?: (open: boolean) => void;
  children?: MyridChildren;
  className?: string;
}): HTMLElement;

export declare function Tabs(props: {
  items: readonly {
    id: string;
    label: string;
    content: MyridChildren;
    disabled?: boolean;
  }[];
  selected?: string;
  onChange?: (id: string) => void;
  label?: string;
  className?: string;
}): HTMLDivElement;

export declare function Spinner(props?: {
  label?: string;
  size?: number;
  className?: string;
}): HTMLSpanElement;
export declare function Skeleton(props?: {
  width?: string | number;
  height?: string | number;
  className?: string;
  circle?: boolean;
}): HTMLSpanElement;
export declare function Progress(props?: {
  value?: number;
  max?: number;
  label?: string;
  indeterminate?: boolean;
  className?: string;
}): HTMLDivElement;
export declare function LoadingOverlay(props: {
  children?: MyridChildren;
  label?: string;
  className?: string;
}): HTMLDivElement;
export declare function EmptyState(props: {
  title?: string;
  description?: string;
  children?: MyridChildren;
  className?: string;
}): HTMLElement;
export declare function ErrorState(props: {
  title?: string;
  description?: string;
  retryLabel?: string;
  onRetry?: () => void;
  className?: string;
}): HTMLElement;
export declare function Toast(props: {
  message: string;
  durationMs?: number;
  onClose?: () => void;
  label?: string;
  className?: string;
}): HTMLDivElement;

export declare function Card(props: {
  children?: MyridChildren;
  className?: string;
  title?: string;
}): HTMLElement;
export declare function Badge(props?: {
  children?: MyridChildren;
  tone?: "neutral" | "success" | "warning" | "danger";
  className?: string;
}): HTMLSpanElement;
export declare function Avatar(props: {
  src?: string;
  name: string;
  size?: number;
  className?: string;
}): HTMLSpanElement;

/** Native radio controls grouped by a labeled fieldset. */
export declare function RadioGroup(props: {
  name: string;
  label: string;
  value?: string | (() => string);
  options: readonly { value: string; label: string; disabled?: boolean }[];
  onChange?: (value: string, event: Event) => void;
  required?: boolean;
  className?: string;
}): HTMLFieldSetElement;
/** Labeled native range input with a live value output. */
export declare function Slider(props: {
  label: string;
  value?: number | (() => number);
  min?: number;
  max?: number;
  step?: number;
  onChange?: (value: number, event: Event) => void;
  disabled?: boolean;
  className?: string;
}): HTMLLabelElement;
/** Native datalist based combobox. */
export declare function Combobox(props: {
  label: string;
  options: readonly string[];
  value?: string | (() => string);
  onChange?: (value: string, event: Event) => void;
  disabled?: boolean;
  className?: string;
}): HTMLLabelElement;
/** Native, keyboard-operable select listbox. */
export declare function Listbox(props: {
  label: string;
  children?: MyridChildren;
  value?: string | (() => string);
  multiple?: boolean;
  size?: number;
  onChange?: (value: string | readonly string[], event: Event) => void;
  className?: string;
}): HTMLSelectElement;
export declare function Breadcrumbs(props: {
  items: readonly { label: string; href?: string }[];
  label?: string;
  className?: string;
}): HTMLElement;
export declare function Pagination(props: {
  page: number;
  pages: number;
  onChange: (page: number) => void;
  label?: string;
  className?: string;
}): HTMLElement;
export declare function NavigationMenu(props: {
  items: readonly { label: string; href: string; current?: boolean }[];
  label?: string;
  className?: string;
}): HTMLElement;
export declare function Popover(props: {
  label: string;
  children?: MyridChildren;
  open?: boolean;
  onOpenChange?: (open: boolean) => void;
  className?: string;
}): HTMLDetailsElement;
export declare function Tooltip(props: {
  label: string;
  children?: MyridChildren;
  className?: string;
}): HTMLSpanElement;
export declare function Sheet(
  props: Parameters<typeof Dialog>[0],
): HTMLDialogElement;
export declare function AlertDialog(
  props: Parameters<typeof Dialog>[0],
): HTMLDialogElement;
export declare function DropdownMenu(props: {
  label: string;
  items: readonly { label: string; onSelect: () => void; disabled?: boolean }[];
  className?: string;
}): HTMLDetailsElement;
export declare function ContextMenu(props: {
  label: string;
  items: readonly { label: string; onSelect: () => void; disabled?: boolean }[];
  children?: MyridChildren;
  className?: string;
}): HTMLDivElement;
export declare function Menubar(props: {
  items: readonly { label: string; onSelect: () => void; disabled?: boolean }[];
  label?: string;
  className?: string;
}): HTMLDivElement;
export declare function ScrollArea(props: {
  children?: MyridChildren;
  label: string;
  className?: string;
}): HTMLDivElement;
export declare function Table(props: {
  headers: readonly string[];
  rows: readonly (readonly MyridChildren[])[];
  caption?: string;
  className?: string;
}): HTMLTableElement;
export declare function Notification(
  props: Parameters<typeof Toast>[0],
): HTMLDivElement;
export declare function FormControl(
  props: Parameters<typeof FormField>[0],
): HTMLElement;
export declare function Separator(props?: {
  orientation?: "horizontal" | "vertical";
  decorative?: boolean;
  className?: string;
}): HTMLHRElement;
