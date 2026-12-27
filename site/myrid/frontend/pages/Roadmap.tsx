import { Badge, Card } from "@myrid/ui";
import s from "./Roadmap.module.css";

const TODAY = [
  ["Compiler", "TSX lowering in Rust, a module graph and hashed native ES modules."],
  ["Styling", "CSS Modules, nesting and minification through Lightning CSS."],
  ["Delivery", "Eager, progressive or adaptive preloading of lazy modules."],
  ["Tooling", "init, check, analyze, build, dev and preview commands."],
];

const NEXT = [
  ["Leaner output", "Export-level tree shaking and optimization passes that preserve behavior."],
  ["Transparency", "Reports that explain what the compiler changed, and source maps."],
  ["Faster dev loop", "Incremental rebuilds in place of full rebuilds."],
  ["Integrations", "An optional FastAPI package with OpenAPI type generation."],
  ["Editor support", "A VS Code extension with diagnostics and snippets."],
  ["Motion", "Enter and exit transitions that respect reduced motion."],
];

export function Roadmap() {
  return (
    <div className={s.page}>
      <h1>What Myrid aims to provide</h1>
      <p>One codebase, many delivery units, and a build you can inspect.</p>
      <h2>Working today <Badge tone="success">alpha</Badge></h2>
      <div className={s.grid}>
        {TODAY.map(([title, text]) => <Card title={title}><p>{text}</p></Card>)}
      </div>
      <h2>Where it is going <Badge tone="warning">planned</Badge></h2>
      <div className={s.grid}>
        {NEXT.map(([title, text]) => <Card title={title}><p>{text}</p></Card>)}
      </div>
    </div>
  );
}
