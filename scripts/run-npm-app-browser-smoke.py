"""Verify the installed-package example in headless Firefox without fetching dependencies."""

from __future__ import annotations

import json
import shutil
import subprocess
import tempfile
import threading
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import parse_qs, urlparse


ROOT = Path(__file__).resolve().parents[1]
APP = ROOT / "examples" / "npm-app"
result: list[str] = []
finished = threading.Event()


class Handler(SimpleHTTPRequestHandler):
    def do_GET(self) -> None:
        request = urlparse(self.path)
        if request.path == "/__npm-app-result":
            result.append(parse_qs(request.query).get("value", ["missing result"])[0])
            finished.set()
            self.send_response(204)
            self.end_headers()
            return
        super().do_GET()

    def log_message(self, _format: str, *_args: object) -> None:
        pass


def main() -> int:
    firefox = shutil.which("firefox") or shutil.which("firefox-esr")
    if firefox is None:
        print("Firefox is not installed.")
        return 2
    if not (APP / "node_modules" / "nanoid" / "package.json").is_file():
        print("Install the example dependencies first: npm ci --prefix examples/npm-app --workspaces=false")
        return 2

    build = subprocess.run(
        ["cargo", "run", "--quiet", "-p", "myrid-cli", "--", "build", str(APP)],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
    )
    if build.returncode != 0:
        print(f"Failed to build the npm application example:\n{build.stderr}")
        return build.returncode

    dist = APP / "dist"
    manifest = json.loads((dist / "manifest.json").read_text(encoding="utf-8"))
    modules = manifest.get("modules", [])
    entry = next((module for module in modules if module.get("id") == "frontend/main.tsx"), None)
    lazy = next(
        (module for module in modules if module.get("id") == "frontend/routes/feature.tsx"),
        None,
    )
    has_nanoid = any(
        module.get("id", "").startswith("node_modules/nanoid/") for module in modules
    )
    if entry is None or lazy is None or not has_nanoid:
        print("Build output is missing the app, lazy route, or installed nanoid modules.")
        return 1
    if (dist / "node_modules").exists():
        print("Build output contains a copied node_modules directory.")
        return 1

    with tempfile.TemporaryDirectory(prefix="myrid-npm-app-firefox-") as temp:
        static = Path(temp) / "static"
        shutil.copytree(dist, static)
        (static / "verify.html").write_text(
            _browser_harness(),
            encoding="utf-8",
        )
        server = ThreadingHTTPServer(
            ("127.0.0.1", 0), partial(Handler, directory=static)
        )
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            with tempfile.TemporaryDirectory(prefix="myrid-firefox-profile-") as profile:
                url = f"http://127.0.0.1:{server.server_port}/verify.html"
                process = subprocess.Popen(
                    [firefox, "--headless", "--no-remote", "--profile", profile, url],
                    cwd=ROOT,
                    stdout=subprocess.DEVNULL,
                    stderr=subprocess.DEVNULL,
                )
                try:
                    if not finished.wait(20):
                        print("Firefox npm application smoke test timed out.")
                        return 1
                    print(result[-1])
                    return 0 if result[-1].startswith("PASS:") else 1
                finally:
                    process.terminate()
                    try:
                        process.wait(timeout=5)
                    except subprocess.TimeoutExpired:
                        process.kill()
        finally:
            server.shutdown()
            server.server_close()


def _browser_harness() -> str:
    return r'''<!doctype html><iframe src="/"></iframe><script>
(async () => {
  const report = async (value) => fetch(`/__npm-app-result?value=${encodeURIComponent(value)}`);
  try {
    const frame = document.querySelector("iframe");
    await new Promise((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error("app load timed out")), 10000);
      frame.addEventListener("load", () => { clearTimeout(timer); resolve(); }, { once: true });
    });
    const win = frame.contentWindow;
    const doc = frame.contentDocument;
    const waitFor = async (predicate, label) => {
      const deadline = Date.now() + 10000;
      while (Date.now() < deadline) {
        const value = predicate();
        if (value) return value;
        await new Promise((resolve) => setTimeout(resolve, 30));
      }
      throw new Error(`${label} timed out; body=${doc.body.innerText}`);
    };
    const session = await waitFor(() => doc.querySelector("#session-id")?.textContent, "nanoid render");
    if (session.replace("Session ID:", "").trim().length !== 8) throw new Error("nanoid output had the wrong length");
    doc.querySelector("#visit-button").click();
    await waitFor(() => doc.querySelector("#visit-count")?.textContent.includes("1"), "signal update");
    const manifest = await (await fetch("/manifest.json")).json();
    const entry = manifest.modules.find((module) => module.id === "frontend/main.tsx");
    if (!entry?.dynamic_dependencies.includes("frontend/routes/feature.tsx")) throw new Error("lazy route missing from manifest");
    doc.querySelector("#feature-link").click();
    const feature = await waitFor(() => doc.querySelector("#feature-id")?.textContent, "lazy route render");
    if (!feature.includes("example")) throw new Error(`unexpected route content: ${feature}`);
    const lazy = manifest.modules.find((module) => module.id === "frontend/routes/feature.tsx");
    const lazyUrl = new URL(lazy.file, win.location.origin).href;
    if (!win.performance.getEntriesByName(lazyUrl).length) throw new Error("lazy route module was not requested");
    await report("PASS: nanoid, signal update, and lazy npm-app route rendered in Firefox");
  } catch (error) {
    await report(`FAIL: ${error?.message || error}`);
  }
})();
</script>'''


if __name__ == "__main__":
    raise SystemExit(main())
