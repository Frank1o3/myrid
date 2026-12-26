import json
import tempfile
import unittest
from pathlib import Path

from starlette.websockets import WebSocketDisconnect

from fastapi.testclient import TestClient

from fastapi_app import DIST, app


class FastApiDeploymentTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        if not (DIST / "index.html").is_file() or not (DIST / "manifest.json").is_file():
            raise RuntimeError("Build examples/hello before running FastAPI deployment tests")
        cls.client = TestClient(app)
        cls.manifest = json.loads((DIST / "manifest.json").read_text(encoding="utf-8"))

    def test_document_routes_and_asset_404s(self) -> None:
        for path in ("/", "/index.html", "/dashboard", "/users/123", "/unknown-app-route"):
            response = self.client.get(path, headers={"accept": "text/html"})
            self.assertEqual(response.status_code, 200, path)
            self.assertIn("text/html", response.headers["content-type"])
            self.assertEqual(response.text, (DIST / "index.html").read_text(encoding="utf-8"))
            self.assertEqual(response.headers["cache-control"], "no-cache")

        for path in (
            "/missing.js",
            "/missing.css",
            "/missing.woff2",
            "/missing.webp",
            "/assets/missing.js",
            "/assets/missing.css",
        ):
            response = self.client.get(path, headers={"accept": "text/html"})
            self.assertEqual(response.status_code, 404, path)
            self.assertNotIn("<html", response.text.lower())

        for path in ("/", "/index.html", "/dashboard"):
            self.assertEqual(
                self.client.get(path, headers={"accept": "application/json"}).status_code,
                404,
            )
            self.assertEqual(
                self.client.get(path, headers={"accept": "text/html;q=0"}).status_code,
                404,
            )

    def test_manifest_assets_mime_types_and_cache_headers(self) -> None:
        manifest_response = self.client.get("/manifest.json")
        self.assertEqual(manifest_response.status_code, 200)
        self.assertIn("application/json", manifest_response.headers["content-type"])
        self.assertEqual(manifest_response.headers["cache-control"], "no-cache")

        record = next(module for module in self.manifest["modules"] if module["id"] == "src/main.tsx")
        asset_response = self.client.get("/" + record["file"])
        self.assertEqual(asset_response.status_code, 200)
        self.assertIn("javascript", asset_response.headers["content-type"])
        self.assertEqual(
            asset_response.headers["cache-control"],
            "public, max-age=31536000, immutable",
        )

        stylesheet = self.manifest["stylesheets"][0]
        css_response = self.client.get("/" + stylesheet["file"])
        self.assertEqual(css_response.status_code, 200)
        self.assertIn("text/css", css_response.headers["content-type"])
        self.assertEqual(css_response.headers["cache-control"], "public, max-age=31536000, immutable")

        with tempfile.NamedTemporaryFile(
            mode="w", suffix=".txt", dir=DIST / "assets", delete=False, encoding="utf-8"
        ) as unhashed_file:
            unhashed_file.write("unhashed sample")
            unhashed_path = Path(unhashed_file.name)
        try:
            unhashed = self.client.get(f"/assets/{unhashed_path.name}")
            self.assertEqual(unhashed.status_code, 200)
            self.assertEqual(unhashed.headers["cache-control"], "no-cache")
        finally:
            unhashed_path.unlink(missing_ok=True)

    def test_api_and_websocket_paths_do_not_receive_the_shell(self) -> None:
        health = self.client.get("/api/health", headers={"accept": "text/html"})
        self.assertEqual(health.status_code, 200)
        self.assertIn("application/json", health.headers["content-type"])
        self.assertEqual(health.json(), {"status": "ok"})
        missing_api = self.client.get("/api/missing", headers={"accept": "text/html"})
        self.assertEqual(missing_api.status_code, 404)
        self.assertIn("application/json", missing_api.headers["content-type"])
        self.assertEqual(self.client.post("/dashboard", headers={"accept": "text/html"}).status_code, 405)

        with self.assertRaises(WebSocketDisconnect):
            with self.client.websocket_connect("/ws/example") as websocket:
                websocket.receive_text()


if __name__ == "__main__":
    unittest.main()
