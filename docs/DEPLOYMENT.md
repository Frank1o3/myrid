# Static SPA deployment

Publish the contents of the generated `dist` directory as a unit. The hosting layer must serve
`index.html` for eligible application document navigations so the browser can load the app and
match its current path. A missing asset must return a real 404; it must never receive the SPA
shell. Keep API and WebSocket namespaces outside the document fallback.

By default generated assets use `/assets/...` from the origin root. Set `[build].base` to an
origin-relative prefix such as `"/my-app/"` when publishing below a URL subpath. Generated HTML
stylesheet and module-preload URLs, manifest asset paths, and rewritten CSS media URLs use that
prefix; module-to-module imports stay relative so browser ESM resolution continues to work under
the same mount point. The value is normalized and rejects traversal, query, and fragment input.
Generated HTML attribute values are escaped before output. The manifest currently uses schema
version 4; each module lists its direct stylesheet source IDs, while lazy stylesheet closure is
derived from module dependencies and stylesheet `imports`.

```toml
[build]
base = "/my-app/"
delivery = "adaptive"
```

## Cache behavior

- Revalidate `index.html` so it can point to the latest hashed module graph.
- Revalidate `manifest.json` when it is served.
- Hashed JS, CSS, and media files can use
  `Cache-Control: public, max-age=31536000, immutable` because their names change with content.
- Do not mark unhashed files immutable. The examples revalidate them.
- Publish a fresh output directory or remove stale generated assets as part of deployment. The
  compiler intentionally leaves unrelated files in the configured output directory.

## Nginx

[`examples/deploy/nginx.conf`](../examples/deploy/nginx.conf) is a standalone `http` configuration
with a static server on port 8080. Replace its `root` with the absolute path to the built
`examples/hello/dist` directory. It uses `try_files` for real asset 404s and only sends the shell
for GET/HEAD requests that advertise `text/html`. `/api` and `/ws` are proxied separately to a
backend on `127.0.0.1:8000`; adjust that address for your deployment. The sample WebSocket proxy
preserves the upgrade headers.

Validate and run it with an installed Nginx binary:

```sh
cargo run -p myrid-cli -- build examples/hello
nginx -t -c "$PWD/examples/deploy/nginx.conf"
nginx -c "$PWD/examples/deploy/nginx.conf"
```

The example config requires a `mime.types` file in Nginx's configured prefix. The Nginx server
does not provide the sample API itself; its API and WebSocket locations remain separate from the
SPA fallback.

## FastAPI

[`examples/deploy/fastapi_app.py`](../examples/deploy/fastapi_app.py) mounts `dist/assets` through
Starlette `StaticFiles` before registering the constrained document fallback. It serves the
manifest explicitly, keeps `/api` and `/ws` paths separate, and returns 404 for missing asset-like
paths even when the request accepts HTML. Its `/api/health` endpoint only demonstrates routing;
the WebSocket example accepts and closes with a policy code to demonstrate that it does not return
the SPA shell.

```sh
cargo run -p myrid-cli -- build examples/hello
python3 -m venv .venv
. .venv/bin/activate
python -m pip install -r examples/deploy/requirements.txt
uvicorn fastapi_app:app --app-dir examples/deploy --host 127.0.0.1 --port 8000
```

Set `MYRID_DIST` to serve another generated directory. Run direct response checks after building:

```sh
python -m unittest discover -s examples/deploy -p 'test_*.py'
```

Both examples use the URL path and request method/headers to constrain fallback behavior. They do
not add authentication or application business logic.
