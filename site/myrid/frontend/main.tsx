import { signal } from "@myrid/runtime";

const count = signal(0);

export function App() {
  return (
    <main>
      <h1>Myrid application</h1>
      <p>Count: {count.get()}</p>
      <button id="increment" onClick={() => count.update((value) => value + 1)}>
        Increment
      </button>
    </main>
  );
}
