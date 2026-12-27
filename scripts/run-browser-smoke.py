"""Run the browser smoke page in Firefox headless and wait for its explicit result signal."""

from __future__ import annotations

import json
import shutil
import subprocess
import sys
import tempfile
import threading
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import parse_qs, unquote, urlencode, urlparse


ROOT = Path(__file__).resolve().parents[1]
BUILD_ASSETS = (ROOT / "examples" / "hello" / "dist" / "assets").resolve()
NPM_DIST: Path | None = None
FRAMEWORK_DIST: Path | None = None
result: list[str] = []
finished = threading.Event()


class Handler(SimpleHTTPRequestHandler):
    def translate_path(self, path: str) -> str:
        request_path = unquote(urlparse(path).path)
        if request_path.startswith("/framework/") and FRAMEWORK_DIST is not None:
            relative = Path(request_path.removeprefix("/framework/"))
            resolved = (FRAMEWORK_DIST / relative).resolve()
            if resolved == FRAMEWORK_DIST or FRAMEWORK_DIST in resolved.parents:
                return str(resolved)
            return str(FRAMEWORK_DIST / "__invalid_asset_path__")
        if request_path.startswith("/npm/") and NPM_DIST is not None:
            relative = Path(request_path.removeprefix("/npm/"))
            resolved = (NPM_DIST / relative).resolve()
            if resolved == NPM_DIST or NPM_DIST in resolved.parents:
                return str(resolved)
            return str(NPM_DIST / "__invalid_asset_path__")
        if request_path.startswith("/assets/"):
            relative = Path(request_path.removeprefix("/assets/"))
            resolved = (BUILD_ASSETS / relative).resolve()
            if resolved == BUILD_ASSETS or BUILD_ASSETS in resolved.parents:
                return str(resolved)
            return str(BUILD_ASSETS / "__invalid_asset_path__")
        return super().translate_path(path)

    def do_GET(self) -> None:
        request = urlparse(self.path)
        if request.path == "/__myrid-smoke-result":
            result.append(parse_qs(request.query).get("value", ["missing result"])[0])
            finished.set()
            self.send_response(204)
            self.end_headers()
            return
        super().do_GET()

    def log_message(self, _format: str, *_args: object) -> None:
        pass


def install_fixture_packages(project: Path) -> None:
    packages = project / "packages"
    node_modules = project / "node_modules"
    shutil.copytree(packages / "core", node_modules / "@scope" / "core")
    shutil.copytree(
        packages / "nested-child",
        node_modules / "@scope" / "core" / "node_modules" / "child",
    )
    shutil.copytree(packages / "unused-package", node_modules / "unused-package")
    shutil.rmtree(packages)


def main() -> int:
    firefox = shutil.which("firefox") or shutil.which("firefox-esr")
    if firefox is None:
        print("Firefox is not installed.")
        return 2
    with tempfile.TemporaryDirectory(prefix="myrid-npm-browser-project-") as project_dir:
        project = Path(project_dir)
        fixture = (
            ROOT
            / "crates"
            / "myrid-compiler"
            / "tests"
            / "fixtures"
            / "npm"
            / "browser-esm"
        )
        shutil.copytree(fixture, project, dirs_exist_ok=True)
        install_fixture_packages(project)
        (project / "myrid.toml").write_text(
            'entry = "src/main.tsx"\n[build]\nbase = "/npm/"\n', encoding="utf-8"
        )
        framework_project = ROOT / "examples" / "framework"
        for project_to_build in (
            ROOT / "examples" / "hello",
            framework_project,
            project,
        ):
            build = subprocess.run(
                [
                    "cargo",
                    "run",
                    "--quiet",
                    "-p",
                    "myrid-cli",
                    "--",
                    "build",
                    str(project_to_build),
                ],
                cwd=ROOT,
                capture_output=True,
                text=True,
                check=False,
            )
            if build.returncode != 0:
                print(f"Failed to build browser smoke project {project_to_build}:\n{build.stderr}")
                return build.returncode
        global NPM_DIST
        NPM_DIST = (project / "dist").resolve()
        manifest = json.loads((NPM_DIST / "manifest.json").read_text(encoding="utf-8"))
        npm_entry = manifest["entrypoints"]["app"]["file"]
        global FRAMEWORK_DIST
        FRAMEWORK_DIST = (framework_project / "dist").resolve()
        framework_manifest = json.loads(
            (FRAMEWORK_DIST / "manifest.json").read_text(encoding="utf-8")
        )
        framework_entry = framework_manifest["entrypoints"]["app"]["file"]

        server = ThreadingHTTPServer(("127.0.0.1", 0), partial(Handler, directory=ROOT))
        server_thread = threading.Thread(target=server.serve_forever, daemon=True)
        server_thread.start()
        with tempfile.TemporaryDirectory(prefix="myrid-firefox-") as profile:
            query = urlencode(
                {"npmEntry": npm_entry, "frameworkEntry": framework_entry}
            )
            url = f"http://127.0.0.1:{server.server_port}/tests/browser-smoke.html?{query}"
            process = subprocess.Popen(
                [firefox, "--headless", "--no-remote", "--profile", profile, url],
                cwd=ROOT,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            )
            try:
                if not finished.wait(60):
                    print("Firefox browser smoke test did not report a result within 60 seconds.")
                    return 1
                print(result[-1])
                return 0 if result[-1] == "PASS" else 1
            finally:
                process.terminate()
                try:
                    process.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    process.kill()
                server.shutdown()
                server.server_close()
        NPM_DIST = None
        FRAMEWORK_DIST = None


if __name__ == "__main__":
    if "--benchmark" in sys.argv[1:]:
        arguments = [argument for argument in sys.argv[1:] if argument != "--benchmark"]
        from run_browser_benchmark import main as benchmark_main

        raise SystemExit(benchmark_main(arguments))
    raise SystemExit(main())
