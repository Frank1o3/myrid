import { computed, signal } from "@myrid/runtime";
import s from "./Demo.module.css";

export function Demo() {
  const count = signal(0);
  const doubled = computed(() => count.get() * 2);

  return (
    <section className={s.demo}>
      <h2>Try it live</h2>
      <p>Only the text that depends on the signal updates.</p>
      <strong className={s.value}>{count.get()}</strong>
      <p>doubled: {doubled.get()}</p>
      <div className={s.actions}>
        <button type="button" onClick={() => count.update((n) => n + 1)}>Increment</button>
        <button type="button" onClick={() => count.set(0)}>Reset</button>
      </div>
    </section>
  );
}
