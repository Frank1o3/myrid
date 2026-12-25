import "./styles/global.css";
import { signal } from "@myrid/runtime";
import Button from "./components/Button";
import { Card } from "./components/Card";
import { CounterReadout } from "./components/CounterReadout";

export function App() {
  const count = signal(0);

  return (
    <main className="page">
      <h1>Hello from Myrid</h1>
      <Card title="Counter">
        <CounterReadout id="count" label="Count" count={count} />
        <Button
          id="increment"
          label="Increment"
          onClick={() => count.update((value) => value + 1)}
        />
      </Card>
    </main>
  );
}
