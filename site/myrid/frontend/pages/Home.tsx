import { Link } from "@myrid/router";
import { Badge, Card } from "@myrid/ui";
import { router } from "../router";
import { Demo } from "../components/Demo";
import s from "./Home.module.css";

const IDEAS = [
  ["Compiler-first", "Rust tooling understands the whole project graph before anything is emitted."],
  ["Fine-grained", "Signals update the DOM nodes that depend on them. No virtual DOM."],
  ["Static-first", "Plain HTML, CSS and ES modules that any static host can serve."],
];

const PACKAGES = [
  ["@myrid/runtime", "Signals, effects, ownership and resources."],
  ["@myrid/router", "History routing, layouts, guards and lazy routes."],
  ["@myrid/client", "A small wrapper over Fetch."],
  ["@myrid/realtime", "WebSocket and EventSource with cleanup."],
  ["@myrid/ui", "Forms, menus, dialogs, tabs and more."],
];

export function Home() {
  return (
    <div>
      <section className={s.hero}>
        <Badge tone="warning">Pre-alpha</Badge>
        <h1>Write TSX. <span>Ship the plain web.</span></h1>
        <p>Modular Yet Reactive Interface Development: a compiler-first UI framework. This site is built with it.</p>
        <Link router={router} to="/start" className={s.cta}>Get started →</Link>
      </section>

      <section className={s.story}>
        <h2>Why it exists</h2>
        <p>A UI project is a graph of components, styles, routes and features. Myrid asks: what if the build understood that graph, so the browser only had to run the interface?</p>
        <p>The name stands for the idea above and nods to “myriad”: many independent pieces working as one application.</p>
      </section>

      <div className={s.grid}>
        {IDEAS.map(([title, text]) => <Card title={title}><p>{text}</p></Card>)}
      </div>

      <Demo />

      <h2>The packages</h2>
      <div className={s.grid}>
        {PACKAGES.map(([name, text]) => <Card title={name} className={s.pkg}><p>{text}</p></Card>)}
      </div>
    </div>
  );
}
