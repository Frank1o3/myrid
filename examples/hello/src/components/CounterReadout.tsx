import type { Signal } from "@myrid/runtime";

export interface CounterReadoutProps {
  id?: string;
  label: string;
  count: Signal<number>;
}

export function CounterReadout(props: CounterReadoutProps) {
  return (
    <p id={props.id}>
      {props.label}: {props.count.get()}
    </p>
  );
}
