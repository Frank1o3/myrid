"""Run the browser smoke page in Firefox headless and wait for its explicit result signal."""

from __future__ import annotations

import shutil
import subprocess
import tempfile
import threading
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import parse_qs, urlparse


ROOT = Path(__file__).resolve().parents[1]
result: list[str] = []
finished = threading.Event()


class Handler(SimpleHTTPRequestHandler):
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


def main() -> int:
    firefox = shutil.which("firefox") or shutil.which("firefox-esr")
    if firefox is None:
        print("Firefox is not installed.")
        return 2
    server = ThreadingHTTPServer(("127.0.0.1", 0), partial(Handler, directory=ROOT))
    server_thread = threading.Thread(target=server.serve_forever, daemon=True)
    server_thread.start()
    with tempfile.TemporaryDirectory(prefix="myrid-firefox-") as profile:
        url = f"http://127.0.0.1:{server.server_port}/tests/browser-smoke.html"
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


if __name__ == "__main__":
    raise SystemExit(main())
