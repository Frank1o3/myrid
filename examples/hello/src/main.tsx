import { signal } from "@myrid/runtime";

function App() {
  const count = signal(0);

  return (
    <main className="page">
      <h1>Hello from Myrid</h1>
      <p id="count">Count: {count.get()}</p>
      <button id="increment" onClick={() => count.update((value) => value + 1)}>
        Increment
      </button>
    </main>
  );
}
