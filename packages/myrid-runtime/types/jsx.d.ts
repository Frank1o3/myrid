import type { MyridChildren } from "./index.js";

/** Nullish dynamic values remove the attribute. */
type Attr<T> = T | null | undefined;
type Text = Attr<string>;
type Flag = Attr<boolean>;
type Numeric = Attr<number | string>;
type TrueFalse = Attr<"true" | "false">;
type Tristate = Attr<"true" | "false" | "mixed">;
type Style =
  | Text
  | Readonly<Record<string, string | number | boolean | null | undefined>>;

type EventHandler<T, E extends Event> =
  | ((event: E & { readonly currentTarget: T }) => void)
  | { handleEvent(event: E): void }
  | null
  | undefined;

interface EventAttributes<T> {
  onClick?: EventHandler<T, MouseEvent>;
  onInput?: EventHandler<T, Event>;
  onChange?: EventHandler<T, Event>;
  onSubmit?: EventHandler<T, SubmitEvent>;
  onFocus?: EventHandler<T, FocusEvent>;
  onBlur?: EventHandler<T, FocusEvent>;
  onKeyDown?: EventHandler<T, KeyboardEvent>;
  onKeyUp?: EventHandler<T, KeyboardEvent>;
}

interface AriaAttributes {
  role?: Text;
  "aria-activedescendant"?: Text;
  "aria-atomic"?: TrueFalse;
  "aria-autocomplete"?: Attr<"none" | "inline" | "list" | "both">;
  "aria-busy"?: TrueFalse;
  "aria-checked"?: Tristate;
  "aria-colcount"?: Numeric;
  "aria-colindex"?: Numeric;
  "aria-colspan"?: Numeric;
  "aria-controls"?: Text;
  "aria-current"?: Attr<
    "page" | "step" | "location" | "date" | "time" | "true" | "false"
  >;
  "aria-describedby"?: Text;
  "aria-description"?: Text;
  "aria-details"?: Text;
  "aria-disabled"?: TrueFalse;
  "aria-errormessage"?: Text;
  "aria-expanded"?: TrueFalse;
  "aria-flowto"?: Text;
  "aria-haspopup"?: Attr<
    "true" | "false" | "menu" | "listbox" | "tree" | "grid" | "dialog"
  >;
  "aria-hidden"?: TrueFalse;
  "aria-invalid"?: Attr<"true" | "false" | "grammar" | "spelling">;
  "aria-keyshortcuts"?: Text;
  "aria-label"?: Text;
  "aria-labelledby"?: Text;
  "aria-level"?: Numeric;
  "aria-live"?: Attr<"off" | "polite" | "assertive">;
  "aria-modal"?: TrueFalse;
  "aria-multiline"?: TrueFalse;
  "aria-multiselectable"?: TrueFalse;
  "aria-orientation"?: Attr<"horizontal" | "vertical">;
  "aria-owns"?: Text;
  "aria-placeholder"?: Text;
  "aria-posinset"?: Numeric;
  "aria-pressed"?: Tristate;
  "aria-readonly"?: TrueFalse;
  "aria-relevant"?: Text;
  "aria-required"?: TrueFalse;
  "aria-roledescription"?: Text;
  "aria-rowcount"?: Numeric;
  "aria-rowindex"?: Numeric;
  "aria-rowspan"?: Numeric;
  "aria-selected"?: TrueFalse;
  "aria-setsize"?: Numeric;
  "aria-sort"?: Attr<"none" | "ascending" | "descending" | "other">;
  "aria-valuemax"?: Numeric;
  "aria-valuemin"?: Numeric;
  "aria-valuenow"?: Numeric;
  "aria-valuetext"?: Text;
}

interface GlobalAttributes<T> extends AriaAttributes, EventAttributes<T> {
  children?: MyridChildren;
  ref?: ((element: T | null) => void) | { current: T | null };
  id?: Text;
  class?: Text;
  className?: Text;
  style?: Style;
  title?: Text;
  lang?: Text;
  dir?: Attr<"ltr" | "rtl" | "auto">;
  hidden?: Flag;
  inert?: Flag;
  autofocus?: Flag;
  tabindex?: Numeric;
  accesskey?: Text;
  slot?: Text;
  part?: Text;
  nonce?: Text;
  draggable?: TrueFalse;
  spellcheck?: TrueFalse;
  contenteditable?: Attr<"" | "true" | "false" | "plaintext-only">;
  translate?: Attr<"yes" | "no">;
  popover?: Attr<"" | "auto" | "manual">;
  inputmode?: Attr<
    "none" | "text" | "decimal" | "numeric" | "tel" | "search" | "email" | "url"
  >;
  enterkeyhint?: Attr<
    "enter" | "done" | "go" | "next" | "previous" | "search" | "send"
  >;
  autocapitalize?: Attr<
    "off" | "none" | "on" | "sentences" | "words" | "characters"
  >;
}

interface VoidAttributes<T> extends Omit<GlobalAttributes<T>, "children"> {
  children?: never;
}

interface FetchAttributes {
  crossorigin?: Attr<"" | "anonymous" | "use-credentials">;
  referrerpolicy?: Text;
}

interface SizeAttributes {
  width?: Numeric;
  height?: Numeric;
}

interface FormOverrideAttributes {
  form?: Text;
  formaction?: Text;
  formenctype?: Text;
  formmethod?: Attr<"get" | "post" | "dialog">;
  formnovalidate?: Flag;
  formtarget?: Text;
}

interface AnchorAttributes<T> extends GlobalAttributes<T> {
  href?: Text;
  target?: Text;
  rel?: Text;
  download?: Attr<string | boolean>;
  hreflang?: Text;
  type?: Text;
  ping?: Text;
  referrerpolicy?: Text;
}

interface AreaAttributes extends VoidAttributes<HTMLAreaElement> {
  alt?: Text;
  coords?: Text;
  shape?: Text;
  href?: Text;
  target?: Text;
  rel?: Text;
  download?: Attr<string | boolean>;
}

interface ButtonAttributes
  extends GlobalAttributes<HTMLButtonElement>, FormOverrideAttributes {
  type?: Attr<"button" | "submit" | "reset">;
  name?: Text;
  value?: Numeric;
  disabled?: Flag;
  popovertarget?: Text;
  popovertargetaction?: Attr<"toggle" | "show" | "hide">;
}

interface FormAttributes extends GlobalAttributes<HTMLFormElement> {
  action?: Text;
  method?: Attr<"get" | "post" | "dialog">;
  enctype?: Text;
  target?: Text;
  name?: Text;
  rel?: Text;
  autocomplete?: Attr<"on" | "off">;
  novalidate?: Flag;
  "accept-charset"?: Text;
}

interface InputAttributes
  extends
    VoidAttributes<HTMLInputElement>,
    FormOverrideAttributes,
    SizeAttributes {
  type?: Attr<
    | "button"
    | "checkbox"
    | "color"
    | "date"
    | "datetime-local"
    | "email"
    | "file"
    | "hidden"
    | "image"
    | "month"
    | "number"
    | "password"
    | "radio"
    | "range"
    | "reset"
    | "search"
    | "submit"
    | "tel"
    | "text"
    | "time"
    | "url"
    | "week"
  >;
  name?: Text;
  value?: Numeric | boolean;
  checked?: Flag;
  disabled?: Flag;
  readOnly?: Flag;
  required?: Flag;
  multiple?: Flag;
  placeholder?: Text;
  autocomplete?: Text;
  accept?: Text;
  capture?: Attr<boolean | "user" | "environment">;
  list?: Text;
  min?: Numeric;
  max?: Numeric;
  step?: Numeric;
  minlength?: Numeric;
  maxlength?: Numeric;
  pattern?: Text;
  size?: Numeric;
  alt?: Text;
  src?: Text;
}

interface TextareaAttributes extends GlobalAttributes<HTMLTextAreaElement> {
  name?: Text;
  value?: Numeric;
  form?: Text;
  disabled?: Flag;
  readOnly?: Flag;
  required?: Flag;
  placeholder?: Text;
  autocomplete?: Text;
  rows?: Numeric;
  cols?: Numeric;
  minlength?: Numeric;
  maxlength?: Numeric;
  wrap?: Attr<"soft" | "hard">;
}

// No `value`: it would be applied before the options exist. Use `selected` on an option.
interface SelectAttributes extends GlobalAttributes<HTMLSelectElement> {
  name?: Text;
  form?: Text;
  disabled?: Flag;
  required?: Flag;
  multiple?: Flag;
  size?: Numeric;
  autocomplete?: Text;
}

interface OptionAttributes extends GlobalAttributes<HTMLOptionElement> {
  value?: Numeric;
  label?: Text;
  selected?: Flag;
  disabled?: Flag;
}

interface ImgAttributes
  extends VoidAttributes<HTMLImageElement>, FetchAttributes, SizeAttributes {
  src?: Text;
  srcset?: Text;
  sizes?: Text;
  alt?: Text;
  loading?: Attr<"eager" | "lazy">;
  decoding?: Attr<"sync" | "async" | "auto">;
  fetchpriority?: Attr<"high" | "low" | "auto">;
  usemap?: Text;
}

interface IframeAttributes
  extends GlobalAttributes<HTMLIFrameElement>, SizeAttributes {
  src?: Text;
  srcdoc?: Text;
  name?: Text;
  sandbox?: Text;
  allow?: Text;
  allowfullscreen?: Flag;
  loading?: Attr<"eager" | "lazy">;
  referrerpolicy?: Text;
}

interface MediaAttributes<T> extends GlobalAttributes<T>, FetchAttributes {
  src?: Text;
  controls?: Flag;
  autoplay?: Flag;
  loop?: Flag;
  muted?: Flag;
  preload?: Attr<"none" | "metadata" | "auto">;
}

interface VideoAttributes
  extends MediaAttributes<HTMLVideoElement>, SizeAttributes {
  poster?: Text;
  playsinline?: Flag;
}

interface SourceAttributes
  extends VoidAttributes<HTMLSourceElement>, SizeAttributes {
  src?: Text;
  srcset?: Text;
  sizes?: Text;
  media?: Text;
  type?: Text;
}

interface TrackAttributes extends VoidAttributes<HTMLTrackElement> {
  src?: Text;
  srclang?: Text;
  label?: Text;
  kind?: Attr<
    "subtitles" | "captions" | "descriptions" | "chapters" | "metadata"
  >;
  default?: Flag;
}

interface CellAttributes<T> extends GlobalAttributes<T> {
  colspan?: Numeric;
  rowspan?: Numeric;
  headers?: Text;
}

/** HTML elements that only need the global attributes. */
type PlainTag =
  | "abbr"
  | "address"
  | "article"
  | "aside"
  | "b"
  | "bdi"
  | "bdo"
  | "caption"
  | "cite"
  | "code"
  | "datalist"
  | "dd"
  | "dfn"
  | "div"
  | "dl"
  | "dt"
  | "em"
  | "figcaption"
  | "figure"
  | "footer"
  | "h1"
  | "h2"
  | "h3"
  | "h4"
  | "h5"
  | "h6"
  | "header"
  | "hgroup"
  | "i"
  | "kbd"
  | "legend"
  | "main"
  | "mark"
  | "menu"
  | "nav"
  | "noscript"
  | "p"
  | "picture"
  | "pre"
  | "rp"
  | "rt"
  | "ruby"
  | "s"
  | "samp"
  | "search"
  | "section"
  | "small"
  | "span"
  | "strong"
  | "sub"
  | "summary"
  | "sup"
  | "table"
  | "tbody"
  | "tfoot"
  | "thead"
  | "tr"
  | "u"
  | "ul"
  | "var";

type ElementFor<K extends string> = K extends keyof HTMLElementTagNameMap
  ? HTMLElementTagNameMap[K]
  : HTMLElement;

type PlainElements = { [K in PlainTag]: GlobalAttributes<ElementFor<K>> };

interface SvgAttributes<T extends Element> extends GlobalAttributes<T> {
  xmlns?: Text;
  viewBox?: Text;
  preserveAspectRatio?: Text;
  x?: Numeric;
  y?: Numeric;
  cx?: Numeric;
  cy?: Numeric;
  r?: Numeric;
  rx?: Numeric;
  ry?: Numeric;
  width?: Numeric;
  height?: Numeric;
  d?: Text;
  points?: Text;
  fill?: Text;
  fillOpacity?: Numeric;
  stroke?: Text;
  strokeWidth?: Numeric;
  strokeLinecap?: Attr<"butt" | "round" | "square">;
  strokeLinejoin?: Attr<"arcs" | "bevel" | "miter" | "round">;
  transform?: Text;
  href?: Text;
  offset?: Numeric;
  stopColor?: Text;
  stopOpacity?: Numeric;
  opacity?: Numeric;
}

type SvgTag =
  | "svg"
  | "g"
  | "path"
  | "circle"
  | "rect"
  | "line"
  | "polyline"
  | "polygon"
  | "ellipse"
  | "text"
  | "tspan"
  | "defs"
  | "use"
  | "title"
  | "desc"
  | "clipPath"
  | "mask"
  | "linearGradient"
  | "radialGradient"
  | "stop"
  | "marker"
  | "pattern"
  | "symbol"
  | "foreignObject"
  | "image";
type SvgElements = { [K in SvgTag]: SvgAttributes<SVGElement> };

declare global {
  namespace JSX {
    type Element = Node;

    /** Intrinsic tags and synchronous function components. */
    type ElementType = keyof IntrinsicElements | ((props: never) => Node);

    interface ElementChildrenAttribute {
      children: {};
    }

    interface IntrinsicElements extends PlainElements, SvgElements {
      [tagName: `myrid-${string}`]: GlobalAttributes<HTMLElement> &
        Record<string, unknown>;
      a: AnchorAttributes<HTMLAnchorElement>;
      area: AreaAttributes;
      audio: MediaAttributes<HTMLAudioElement>;
      blockquote: GlobalAttributes<HTMLQuoteElement> & { cite?: Text };
      br: VoidAttributes<HTMLBRElement>;
      button: ButtonAttributes;
      canvas: GlobalAttributes<HTMLCanvasElement> & SizeAttributes;
      col: VoidAttributes<HTMLTableColElement> & { span?: Numeric };
      colgroup: GlobalAttributes<HTMLTableColElement> & { span?: Numeric };
      data: GlobalAttributes<HTMLDataElement> & { value?: Numeric };
      del: GlobalAttributes<HTMLModElement> & { cite?: Text; datetime?: Text };
      details: GlobalAttributes<HTMLDetailsElement> & {
        open?: Flag;
        name?: Text;
      };
      dialog: GlobalAttributes<HTMLDialogElement> & { open?: Flag };
      embed: VoidAttributes<HTMLEmbedElement> &
        SizeAttributes & { src?: Text; type?: Text };
      fieldset: GlobalAttributes<HTMLFieldSetElement> & {
        disabled?: Flag;
        form?: Text;
        name?: Text;
      };
      form: FormAttributes;
      hr: VoidAttributes<HTMLHRElement>;
      iframe: IframeAttributes;
      img: ImgAttributes;
      input: InputAttributes;
      ins: GlobalAttributes<HTMLModElement> & { cite?: Text; datetime?: Text };
      label: GlobalAttributes<HTMLLabelElement> & { for?: Text };
      li: GlobalAttributes<HTMLLIElement> & { value?: Numeric };
      map: GlobalAttributes<HTMLMapElement> & { name?: Text };
      meter: GlobalAttributes<HTMLMeterElement> & {
        value?: Numeric;
        min?: Numeric;
        max?: Numeric;
        low?: Numeric;
        high?: Numeric;
        optimum?: Numeric;
      };
      object: GlobalAttributes<HTMLObjectElement> &
        SizeAttributes & {
          data?: Text;
          type?: Text;
          name?: Text;
          form?: Text;
        };
      ol: GlobalAttributes<HTMLOListElement> & {
        start?: Numeric;
        reversed?: Flag;
        type?: Attr<"1" | "a" | "A" | "i" | "I">;
      };
      optgroup: GlobalAttributes<HTMLOptGroupElement> & {
        label?: Text;
        disabled?: Flag;
      };
      option: OptionAttributes;
      output: GlobalAttributes<HTMLOutputElement> & {
        for?: Text;
        form?: Text;
        name?: Text;
      };
      progress: GlobalAttributes<HTMLProgressElement> & {
        value?: Numeric;
        max?: Numeric;
      };
      q: GlobalAttributes<HTMLQuoteElement> & { cite?: Text };
      select: SelectAttributes;
      source: SourceAttributes;
      td: CellAttributes<HTMLTableCellElement>;
      textarea: TextareaAttributes;
      th: CellAttributes<HTMLTableCellElement> & {
        scope?: Attr<"row" | "col" | "rowgroup" | "colgroup">;
        abbr?: Text;
      };
      time: GlobalAttributes<HTMLTimeElement> & { datetime?: Text };
      track: TrackAttributes;
      video: VideoAttributes;
      wbr: VoidAttributes<HTMLElement>;
    }
  }
}
