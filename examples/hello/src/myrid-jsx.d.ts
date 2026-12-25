declare namespace JSX {
  type Element = Node;

  interface IntrinsicElements {
    [elementName: string]: {
      [attribute: string]: unknown;
      onClick?: (event: MouseEvent) => void;
      onInput?: (event: Event) => void;
    };
  }
}
