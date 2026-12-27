import { signal } from "@myrid/runtime";
import { Button } from "@myrid/ui";

export function SynchronousPage() {
  const count = signal(0);
  return (
    <section aria-labelledby="sync-title">
      <h2 id="sync-title">Synchronous state</h2>
      <p id="sync-count">Count: {count.get()}</p>
      <Button id="sync-increment" onClick={() => count.update((value) => value + 1)}>
        Increment
      </Button>
    </section>
  );
}
