import { Accordion, Tabs } from "@myrid/ui";
import { signal } from "@myrid/runtime";
import s from "./Docs.module.css";

function Code(props: { text: string }) {
  const label = signal("Copy");
  const copy = () => {
    navigator.clipboard.writeText(props.text).then(
      () => label.set("Copied ✓"),
      () => label.set("Copy failed"),
    );
    setTimeout(() => label.set("Copy"), 1500);
  };

  return (
    <div className={s.block}>
      <button type="button" className={s.copy} onClick={copy}>{label.get()}</button>
      <pre className={s.code}><code>{props.text}</code></pre>
    </div>
  );
}

const FAQ = [
  ["Is it production ready?", "No. APIs are still changing."],
  ["Is it React-compatible?", "No. It uses standard TSX with its own semantics."],
  ["Do I need a backend?", "No. The output is static. FastAPI is an optional integration."],
  ["Does it type-check?", "myrid check runs TypeScript when a tsconfig.json exists."],
  ["Does it tree shake?", "Not at the export level yet. That is planned."],
];

export function Start() {
  return (
    <div className={s.page}>
      <h1>Get started</h1>
      <p>You need Rust 1.100.1 or newer, plus Node.js for type checking.</p>
      <Tabs
        label="Setup steps"
        items={[
          { id: "install", label: "1. Install", content: <Code text={"git clone https://github.com/Frank1o3/myrid.git\ncd myrid\ncargo install --path crates/myrid-cli"} /> },
          { id: "create", label: "2. Create", content: <Code text={"myrid init my-app\ncd my-app\nnpm install"} /> },
          { id: "run", label: "3. Run", content: <Code text={"myrid dev\nmyrid build"} /> },
        ]}
      />
      <h2>Your first component</h2>
      <Code text={`import { signal } from "@myrid/runtime";

const count = signal(0);

export function App() {
  return (
    <button onClick={() => count.update((n) => n + 1)}>
      Count: {count.get()}
    </button>
  );
}`} />
    </div>
  );
}

export function Faq() {
  return (
    <div className={s.page}>
      <h1>Questions</h1>
      {FAQ.map(([question, answer]) => <Accordion title={question}><p>{answer}</p></Accordion>)}
    </div>
  );
}
