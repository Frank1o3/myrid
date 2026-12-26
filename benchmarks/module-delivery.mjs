import { execFileSync } from "node:child_process";
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const repository = resolve(fileURLToPath(new URL("..", import.meta.url)));
const temporary = mkdtempSync(join(tmpdir(), "myrid-delivery-benchmark-"));

function write(root, relative, source) {
  const path = join(root, relative);
  mkdirSync(join(path, ".."), { recursive: true });
  writeFileSync(path, source);
}

function createFixture(root, delivery) {
  write(root, "myrid.toml", `entry = "src/main.tsx"\noutput = "dist"\n[build]\ndelivery = "${delivery}"\n`);
  const imports = Array.from({ length: 8 }, (_, index) =>
    `() => import("./routes/Route${index + 1}")`,
  ).join(",");
  write(root, "src/main.tsx", `import "./shell.css";\nexport const routes = [${imports}];\nfunction App() { return <main id="shell">Myrid benchmark</main>; }`);
  write(root, "src/shared.ts", `export const sharedLabel = "shared route data";\n`);
  write(root, "src/shell.css", `body { margin: 0; font-family: sans-serif; }\n`);
  for (let index = 1; index <= 8; index += 1) {
    const payload = "benchmark route payload ".repeat(index * 35);
    write(root, `src/routes/Route${index}.tsx`, `import "./route${index}.css";\nimport { sharedLabel } from "../shared";\nexport function Route${index}() { return <section>${payload}{sharedLabel}</section>; }`);
    write(root, `src/routes/route${index}.css`, `.route-${index} { padding: ${index}px; color: rgb(${index * 20} 40 80); }\n`);
  }
}

function closure(manifest, roots) {
  const byId = new Map(manifest.modules.map((module) => [module.id, module]));
  const found = new Set();
  const pending = [...roots];
  while (pending.length > 0) {
    const id = pending.pop();
    if (found.has(id)) continue;
    found.add(id);
    for (const dependency of byId.get(id)?.dependencies ?? []) pending.push(dependency);
  }
  return [...found].map((id) => byId.get(id)).filter(Boolean);
}

function assetBytes(root, assets) {
  return assets.reduce((sum, asset) => sum + readFileSync(join(root, "dist", asset.file)).byteLength, 0);
}

try {
  for (const mode of ["eager", "progressive", "adaptive"]) {
    const root = join(temporary, mode);
    mkdirSync(root, { recursive: true });
    createFixture(root, mode);
    execFileSync("cargo", ["run", "-q", "-p", "myrid-cli", "--", "build", root], {
      cwd: repository,
      stdio: "ignore",
    });
    const manifest = JSON.parse(readFileSync(join(root, "dist/manifest.json"), "utf8"));
    const app = manifest.entrypoints.app.module;
    const initial = closure(manifest, [app]);
    if (manifest.runtime) initial.push(manifest.runtime);
    const lazy = manifest.modules.filter((module) =>
      manifest.modules.some((owner) => owner.dynamic_dependencies.includes(module.id)),
    );
    const eagerModules = closure(manifest, [...lazy.map((module) => module.id)]);
    if (manifest.runtime) eagerModules.push(manifest.runtime);
    const initialCss = manifest.entrypoints.app.stylesheets.map((file) => ({ file }));
    const lazyCss = manifest.stylesheets.filter((sheet) =>
      sheet.id.includes("/routes/route"),
    ).map((sheet) => ({ file: sheet.file }));
    const cases = mode === "adaptive"
      ? [["fast-4g", true], ["high-latency", false], ["save-data", false], ["information-unavailable", false]]
      : [["configured", mode === "eager"]];
    for (const [scenario, preload] of cases) {
      console.log(JSON.stringify({
        mode,
        scenario,
        initialModuleRequests: initial.length,
        initialJavaScriptBytes: assetBytes(root, initial),
        initialCssRequests: initialCss.length,
        initialCssBytes: assetBytes(root, initialCss),
        idlePreloadRequests: preload ? eagerModules.length + lazyCss.length : 0,
        allRouteJavaScriptBytes: assetBytes(root, eagerModules),
        allRouteCssBytes: assetBytes(root, lazyCss),
        dynamicRouteCount: lazy.length,
        note: "Build-asset baseline; browser timing and network throttling require a browser driver.",
      }));
    }
  }
} finally {
  rmSync(temporary, { recursive: true, force: true });
}
