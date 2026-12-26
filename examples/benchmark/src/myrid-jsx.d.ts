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
        href?: string;
        type?: string;
        value?: string | number | boolean;
        onClick?: (event: MouseEvent) => void;
        [attribute: string]: unknown;
      };
    }
  }
}

export {};
