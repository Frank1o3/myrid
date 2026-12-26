"""Small FastAPI host for a generated Myrid `dist` directory."""

from __future__ import annotations

import os
import re
from pathlib import Path

from fastapi import FastAPI, Header, WebSocket
from fastapi.responses import FileResponse, JSONResponse, Response
from fastapi.staticfiles import StaticFiles

DIST = Path(os.environ.get("MYRID_DIST", Path(__file__).resolve().parents[1] / "hello" / "dist"))
INDEX_HTML = DIST / "index.html"
MANIFEST_JSON = DIST / "manifest.json"
ASSET_HASH = re.compile(r"(?:^|/)(?:[^/]*\.)?[0-9a-f]{64}\.[A-Za-z0-9]+$")
app = FastAPI(title="Myrid static SPA example")

# Mount generated assets before the document fallback. StaticFiles returns its own 404.
app.mount("/assets", StaticFiles(directory=DIST / "assets", html=False), name="myrid-assets")


@app.middleware("http")
async def set_static_cache_headers(request, call_next):
    response = await call_next(request)
    path = request.url.path
    if path in {"/", "/index.html", "/manifest.json"}:
        response.headers["Cache-Control"] = "no-cache"
    elif path.startswith("/assets/") and response.status_code in {200, 304}:
        relative = path.removeprefix("/assets/")
        if ASSET_HASH.search(relative):
            response.headers["Cache-Control"] = "public, max-age=31536000, immutable"
        else:
            response.headers["Cache-Control"] = "no-cache"
    return response


@app.get("/manifest.json", include_in_schema=False)
async def manifest() -> FileResponse:
    return FileResponse(MANIFEST_JSON, media_type="application/json")


@app.api_route("/index.html", methods=["GET", "HEAD"], include_in_schema=False)
async def index_document(accept: str = Header(default="")) -> Response:
    if not accepts_html(accept):
        return Response(status_code=404)
    return app_shell()


@app.get("/api/health")
async def health() -> dict[str, str]:
    return {"status": "ok"}


async def api_not_found() -> JSONResponse:
    return JSONResponse({"detail": "API endpoint not found"}, status_code=404)


app.add_api_route("/api", api_not_found, methods=["GET", "HEAD", "POST", "PUT", "PATCH", "DELETE", "OPTIONS"])
app.add_api_route("/api/{path:path}", api_not_found, methods=["GET", "HEAD", "POST", "PUT", "PATCH", "DELETE", "OPTIONS"])


async def websocket_unavailable(websocket: WebSocket) -> None:
    await websocket.accept()
    await websocket.close(code=1008, reason="No WebSocket endpoint is configured in this example")


app.add_api_websocket_route("/ws", websocket_unavailable)
app.add_api_websocket_route("/ws/{path:path}", websocket_unavailable)


def accepts_html(accept: str) -> bool:
    for part in accept.split(","):
        media_type, *parameters = part.strip().split(";")
        if media_type.lower() != "text/html":
            continue
        quality = 1.0
        for parameter in parameters:
            name, separator, value = parameter.strip().partition("=")
            if separator and name.lower() == "q":
                try:
                    quality = float(value)
                except ValueError:
                    quality = 0.0
        if quality > 0:
            return True
    return False


def app_shell() -> FileResponse:
    return FileResponse(INDEX_HTML, media_type="text/html", headers={"Cache-Control": "no-cache"})


@app.api_route("/", methods=["GET", "HEAD"], include_in_schema=False)
async def root_document(accept: str = Header(default="")) -> Response:
    if not accepts_html(accept):
        return Response(status_code=404)
    return app_shell()


@app.api_route("/{path:path}", methods=["GET", "HEAD"], include_in_schema=False)
async def spa_document(path: str, accept: str = Header(default="")) -> Response:
    first_segment = path.split("/", 1)[0].lower()
    if first_segment in {"api", "assets", "manifest.json", "ws"}:
        return Response(status_code=404)
    if Path(path).suffix or not accepts_html(accept):
        return Response(status_code=404)
    return app_shell()
