import type { MyridChildren } from "@myrid/runtime";

declare global {
  namespace JSX {
    type Element = Node;

    interface ElementChildrenAttribute {
      children: {};
    }

    interface IntrinsicElements {
      [elementName: string]: {
        children?: MyridChildren;
        class?: string;
        className?: string;
        id?: string;
        title?: string;
        type?: string;
        name?: string;
        value?: string | number | boolean;
        placeholder?: string;
        disabled?: boolean;
        checked?: boolean;
        hidden?: boolean;
        readOnly?: boolean;
        required?: boolean;
        onClick?: (event: MouseEvent) => void;
        onInput?: (event: Event) => void;
        onChange?: (event: Event) => void;
        onSubmit?: (event: SubmitEvent) => void;
        onFocus?: (event: FocusEvent) => void;
        onBlur?: (event: FocusEvent) => void;
        onKeyDown?: (event: KeyboardEvent) => void;
        onKeyUp?: (event: KeyboardEvent) => void;
        [attribute: string]: unknown;
      };
    }
  }
}

export {};
