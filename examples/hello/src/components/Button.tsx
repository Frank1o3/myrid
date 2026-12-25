import styles from "./Button.module.css";

export interface ButtonProps {
  id?: string;
  label: string;
  disabled?: boolean;
  className?: string;
  onClick?: (event: MouseEvent) => void;
}

export default function Button(props: ButtonProps) {
  return (
    <button
      id={props.id}
      className={props.className ?? styles.shared}
      disabled={props.disabled}
      onClick={props.onClick}
    >
      {props.label}
    </button>
  );
}
