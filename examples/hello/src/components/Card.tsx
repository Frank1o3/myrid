import type { MyridChildren } from "@myrid/runtime";
import styles from "./Card.module.css";

export interface CardProps {
  title: string;
  className?: string;
  children?: MyridChildren;
}

export function Card(props: CardProps) {
  return (
    <section className={props.className ?? `${styles.card} ${styles.shared}`}>
      <h2 className={styles.title}>{props.title}</h2>
      <div class="card-body">{props.children}</div>
    </section>
  );
}
