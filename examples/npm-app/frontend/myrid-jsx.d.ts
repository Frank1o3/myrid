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
        id?: string;
        className?: string;
        href?: string;
        "aria-label"?: string;
        [attribute: string]: unknown;
      };
    }
  }
}

export {};
