import { execFileSync, spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const repository = resolve(fileURLToPath(new URL("..", import.meta.url)));
const arguments_ = process.argv.slice(2);

if (!arguments_.includes("--assets-only")) {
  const result = spawnSync(
    "python3",
    ["scripts/run-browser-smoke.py", "--benchmark", ...arguments_],
    { cwd: repository, stdio: "inherit" },
  );
  if (result.error) throw result.error;
  process.exit(result.status ?? 1);
}

const temporary = mkdtempSync(join(tmpdir(), "myrid-delivery-benchmark-"));

function write(root, relative, source) {
  const path = join(root, relative);
  mkdirSync(join(path, ".."), { recursive: true });
  writeFileSync(path, source);
}

function createFixture(root, delivery) {
  write(
    root,
    "myrid.toml",
    `entry = "src/main.tsx"\noutput = "dist"\n[build]\ndelivery = "${delivery}"\n`,
  );
  cpSync(join(repository, "examples", "benchmark", "src"), join(root, "src"), {
    recursive: true,
  });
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

function stylesheetClosure(manifest, roots) {
  const byId = new Map(manifest.stylesheets.map((stylesheet) => [stylesheet.id, stylesheet]));
  const found = new Set();
  const pending = [...roots];
  while (pending.length > 0) {
    const id = pending.pop();
    if (found.has(id)) continue;
    found.add(id);
    for (const dependency of byId.get(id)?.imports ?? []) pending.push(dependency);
  }
  return [...found].map((id) => byId.get(id)).filter(Boolean);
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
    if (
      manifest.runtime
      && !initial.some((module) => module.id === "@myrid/runtime")
    ) initial.push(manifest.runtime);
    const lazy = manifest.modules.filter((module) =>
      manifest.modules.some((owner) => owner.dynamic_dependencies.includes(module.id)),
    );
    const eagerModules = closure(manifest, [...lazy.map((module) => module.id)]);
    const initialModuleIds = new Set(initial.map((module) => module.id).filter(Boolean));
    const routeModules = eagerModules.filter((module) =>
      !initialModuleIds.has(module.id) && module.id !== "@myrid/runtime",
    );
    const initialCss = manifest.entrypoints.app.stylesheets.map((file) => ({ file }));
    const initialCssIds = new Set(
      manifest.stylesheets
        .filter((stylesheet) => initialCss.some((asset) => asset.file === stylesheet.file))
        .map((stylesheet) => stylesheet.id),
    );
    const initialCssClosure = new Set(
      stylesheetClosure(manifest, [...initialCssIds]).map((stylesheet) => stylesheet.id),
    );
    const lazyCss = stylesheetClosure(
      manifest,
      eagerModules.flatMap((module) => module.stylesheets ?? []),
    ).filter((stylesheet) => !initialCssClosure.has(stylesheet.id));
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
        idlePreloadRequests: preload ? routeModules.length + lazyCss.length : 0,
        allRouteJavaScriptBytes: assetBytes(root, routeModules),
        allRouteCssBytes: assetBytes(root, lazyCss),
        dynamicRouteCount: lazy.length,
        note: "Build-asset output only; run the default browser benchmark for observed transfers and timings.",
      }));
    }
  }
} finally {
  rmSync(temporary, { recursive: true, force: true });
}
