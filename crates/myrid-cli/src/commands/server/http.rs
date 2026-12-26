use std::{
    fs,
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    path::{Component, Path, PathBuf},
    sync::{Arc, RwLock},
    thread,
};

use myrid_compiler::OutputInfo;

#[derive(Clone, Debug)]
pub(super) struct ServerConfig {
    project_root: PathBuf,
    output_dir: PathBuf,
    base: String,
    dev_version: Option<u64>,
}

impl ServerConfig {
    pub(super) fn from_output(output: OutputInfo, dev_version: Option<u64>) -> Self {
        Self {
            project_root: output.project_root,
            output_dir: output.directory,
            base: output.base,
            dev_version,
        }
    }

    pub(super) fn project_root(&self) -> &Path {
        &self.project_root
    }

    pub(super) fn dev_version(&self) -> Option<u64> {
        self.dev_version
    }
}

pub(super) fn serve(
    listener: TcpListener,
    config: Arc<RwLock<ServerConfig>>,
) -> Result<(), String> {
    for connection in listener.incoming() {
        match connection {
            Ok(stream) => {
                let config = Arc::clone(&config);
                if let Err(error) = thread::Builder::new()
                    .name("myrid-http-request".to_owned())
                    .spawn(move || handle_connection(stream, config))
                {
                    eprintln!("myrid server: could not start request handler: {error}");
                }
            }
            Err(error) => return Err(format!("HTTP server accept failed: {error}")),
        }
    }
    Ok(())
}

fn handle_connection(mut stream: TcpStream, config: Arc<RwLock<ServerConfig>>) {
    let Ok(reader_stream) = stream.try_clone() else {
        return;
    };
    let mut reader = BufReader::new(reader_stream);
    let request = match read_request(&mut reader) {
        Ok(Some(request)) => request,
        Ok(None) => return,
        Err(()) => {
            let _ = write_response(&mut stream, error_response(400, "Bad Request"), false);
            return;
        }
    };
    let config = match config.read() {
        Ok(config) => config.clone(),
        Err(_) => {
            let _ = write_response(
                &mut stream,
                error_response(500, "Server configuration unavailable"),
                request.method == "HEAD",
            );
            return;
        }
    };
    let response = route_request(&request, &config);
    let _ = write_response(&mut stream, response, request.method == "HEAD");
}

#[derive(Debug)]
struct Request {
    method: String,
    path: String,
    accept: String,
}

fn read_request(reader: &mut impl BufRead) -> Result<Option<Request>, ()> {
    let mut first_line = String::new();
    if reader.read_line(&mut first_line).map_err(|_| ())? == 0 {
        return Ok(None);
    }
    if first_line.len() > 8192 {
        return Err(());
    }
    let mut parts = first_line.split_whitespace();
    let method = parts.next().ok_or(())?.to_owned();
    let target = parts.next().ok_or(())?;
    let _version = parts.next().ok_or(())?;
    if parts.next().is_some() {
        return Err(());
    }
    let path = target.split('?').next().ok_or(())?.to_owned();
    let mut accept = String::new();
    let mut total_length = first_line.len();
    loop {
        let mut line = String::new();
        let length = reader.read_line(&mut line).map_err(|_| ())?;
        if length == 0 {
            return Err(());
        }
        total_length += length;
        if total_length > 32768 {
            return Err(());
        }
        if line == "\r\n" || line == "\n" {
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("accept")
        {
            accept = value.trim().to_ascii_lowercase();
        }
    }
    Ok(Some(Request {
        method,
        path,
        accept,
    }))
}

#[derive(Debug)]
struct Response {
    status: u16,
    reason: &'static str,
    content_type: &'static str,
    cache_control: &'static str,
    body: Vec<u8>,
    location: Option<String>,
    allow: Option<&'static str>,
}

fn route_request(request: &Request, config: &ServerConfig) -> Response {
    if request.method != "GET" && request.method != "HEAD" {
        let mut response = error_response(405, "Method Not Allowed");
        response.allow = Some("GET, HEAD");
        return response;
    }
    if !request.path.starts_with('/') || request.path.starts_with("//") {
        return error_response(400, "Bad Request");
    }
    if config.base != "/" && request.path == config.base.trim_end_matches('/') {
        let mut response = empty_response(
            308,
            "Permanent Redirect",
            "text/plain; charset=utf-8",
            "no-store",
        );
        response.location = Some(config.base.clone());
        return response;
    }
    let Some(relative_request) = request.path.strip_prefix(&config.base) else {
        return error_response(404, "Not Found");
    };
    let decoded = match decode_path(relative_request) {
        Some(path) => path,
        None => return error_response(400, "Bad Request"),
    };

    if config.dev_version.is_some() && decoded == "__myrid_dev_version" {
        let version = config.dev_version.unwrap_or_default().to_string();
        return empty_response(200, "OK", "text/plain; charset=utf-8", "no-store")
            .with_body(version.into_bytes());
    }
    if config.dev_version.is_some() && decoded == "__myrid_dev_client.js" {
        return empty_response(200, "OK", "text/javascript; charset=utf-8", "no-store")
            .with_body(dev_client_source(&config.base).into_bytes());
    }

    let relative = if decoded.is_empty() {
        PathBuf::from("index.html")
    } else {
        PathBuf::from(&decoded)
    };
    if !safe_relative_path(&relative) {
        return error_response(404, "Not Found");
    }
    let output_root = match config.output_dir.canonicalize() {
        Ok(path) => path,
        Err(_) => return error_response(500, "Build output is unavailable"),
    };
    let candidate = output_root.join(&relative);
    let file = match candidate.canonicalize() {
        Ok(path) if path.starts_with(&output_root) && path.is_file() => path,
        _ if is_spa_document_request(request, &relative) => output_root.join("index.html"),
        _ => return error_response(404, "Not Found"),
    };
    if !file.starts_with(&output_root) || !file.is_file() {
        return error_response(404, "Not Found");
    }
    let body = match fs::read(&file) {
        Ok(body) => body,
        Err(_) => return error_response(404, "Not Found"),
    };
    let relative_to_output = file.strip_prefix(&output_root).unwrap_or(&file);
    let is_document = relative_to_output == Path::new("index.html");
    let mut response = empty_response(
        200,
        "OK",
        mime_type(relative_to_output),
        if is_document {
            "no-store"
        } else if is_fingerprinted(relative_to_output) {
            "public, max-age=31536000, immutable"
        } else {
            "no-store"
        },
    )
    .with_body(body);
    if is_document && config.dev_version.is_some() {
        inject_dev_client(&mut response.body, &config.base);
    }
    response
}

trait ResponseBody {
    fn with_body(self, body: Vec<u8>) -> Self;
}

impl ResponseBody for Response {
    fn with_body(mut self, body: Vec<u8>) -> Self {
        self.body = body;
        self
    }
}

fn safe_relative_path(path: &Path) -> bool {
    path.components()
        .all(|component| matches!(component, Component::Normal(_)))
}

fn decode_path(value: &str) -> Option<String> {
    let bytes = value.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            let high = hex_value(*bytes.get(index + 1)?)?;
            let low = hex_value(*bytes.get(index + 2)?)?;
            decoded.push((high << 4) | low);
            index += 3;
        } else {
            decoded.push(bytes[index]);
            index += 1;
        }
    }
    let decoded = String::from_utf8(decoded).ok()?;
    if decoded.contains(['\\', '\0']) || decoded.chars().any(char::is_control) {
        return None;
    }
    Some(decoded)
}

fn hex_value(value: u8) -> Option<u8> {
    match value {
        b'0'..=b'9' => Some(value - b'0'),
        b'a'..=b'f' => Some(value - b'a' + 10),
        b'A'..=b'F' => Some(value - b'A' + 10),
        _ => None,
    }
}

fn is_spa_document_request(request: &Request, relative: &Path) -> bool {
    if !request.accept.contains("text/html")
        || relative.extension().is_some()
        || relative == Path::new("manifest.json")
    {
        return false;
    }
    !matches!(
        relative.components().next(),
        Some(Component::Normal(first)) if first == "assets" || first == "media"
    )
}

fn mime_type(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("html") => "text/html; charset=utf-8",
        Some("js" | "mjs") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json" | "map") => "application/json; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("ico") => "image/x-icon",
        Some("woff") => "font/woff",
        Some("woff2") => "font/woff2",
        Some("ttf") => "font/ttf",
        Some("otf") => "font/otf",
        Some("wasm") => "application/wasm",
        Some("txt") => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

fn is_fingerprinted(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| {
            name.split('.')
                .any(|part| part.len() == 64 && part.bytes().all(|byte| byte.is_ascii_hexdigit()))
        })
}

fn inject_dev_client(body: &mut Vec<u8>, base: &str) {
    let html = String::from_utf8_lossy(body);
    let script = format!("<script type=\"module\" src=\"{base}__myrid_dev_client.js\"></script>\n");
    let injected = if let Some(position) = html.rfind("</body>") {
        format!("{}{script}{}", &html[..position], &html[position..])
    } else {
        format!("{html}\n{script}")
    };
    *body = injected.into_bytes();
}

fn dev_client_source(base: &str) -> String {
    format!(
        r#"const endpoint = "{base}__myrid_dev_version";
let version;
async function poll() {{
  try {{
    const response = await fetch(endpoint, {{ cache: "no-store" }});
    if (!response.ok) return;
    const next = await response.text();
    if (version !== undefined && version !== next) location.reload();
    version = next;
  }} catch {{}}
}}
void poll();
setInterval(poll, 750);
"#
    )
}

fn empty_response(
    status: u16,
    reason: &'static str,
    content_type: &'static str,
    cache_control: &'static str,
) -> Response {
    Response {
        status,
        reason,
        content_type,
        cache_control,
        body: Vec::new(),
        location: None,
        allow: None,
    }
}

fn error_response(status: u16, reason: &'static str) -> Response {
    empty_response(status, reason, "text/plain; charset=utf-8", "no-store")
        .with_body(reason.as_bytes().to_vec())
}

fn write_response(
    stream: &mut TcpStream,
    response: Response,
    head_only: bool,
) -> std::io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: {}\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n",
        response.status,
        response.reason,
        response.content_type,
        response.body.len(),
        response.cache_control
    )?;
    if let Some(location) = response.location {
        write!(stream, "Location: {location}\r\n")?;
    }
    if let Some(allow) = response.allow {
        write!(stream, "Allow: {allow}\r\n")?;
    }
    stream.write_all(b"\r\n")?;
    if !head_only {
        stream.write_all(&response.body)?;
    }
    stream.flush()
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };

    use super::{Request, ServerConfig, route_request};
    use myrid_compiler::OutputInfo;

    static NEXT_TEST_DIR: AtomicU64 = AtomicU64::new(0);

    struct TestOutput(PathBuf);

    impl TestOutput {
        fn new() -> Self {
            let root = std::env::temp_dir().join(format!(
                "myrid-server-test-{}-{}",
                std::process::id(),
                NEXT_TEST_DIR.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(root.join("assets")).expect("create static output");
            fs::create_dir_all(root.join("node_modules/sample")).expect("create installed package");
            fs::write(root.join("index.html"), "<main>application</main>")
                .expect("write static shell");
            fs::write(root.join("assets/app.0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef.js"), "export {};")
                .expect("write fingerprinted JavaScript");
            Self(root)
        }

        fn config(&self, base: &str, dev_version: Option<u64>) -> ServerConfig {
            let root = self.0.canonicalize().expect("canonical output");
            ServerConfig::from_output(
                OutputInfo {
                    project_root: root.clone(),
                    directory: root,
                    base: base.to_owned(),
                },
                dev_version,
            )
        }
    }

    impl Drop for TestOutput {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn request(method: &str, path: &str, accept: &str) -> Request {
        Request {
            method: method.to_owned(),
            path: path.to_owned(),
            accept: accept.to_owned(),
        }
    }

    #[test]
    fn serves_root_and_subpath_assets_with_mime_and_cache_headers() {
        let output = TestOutput::new();
        let root_response =
            route_request(&request("GET", "/", "text/html"), &output.config("/", None));
        assert_eq!(root_response.status, 200);
        assert_eq!(root_response.content_type, "text/html; charset=utf-8");
        assert_eq!(root_response.cache_control, "no-store");

        let subpath_response = route_request(
            &request(
                "GET",
                "/console/assets/app.0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef.js",
                "*/*",
            ),
            &output.config("/console/", None),
        );
        assert_eq!(subpath_response.status, 200);
        assert_eq!(
            subpath_response.content_type,
            "text/javascript; charset=utf-8"
        );
        assert_eq!(
            subpath_response.cache_control,
            "public, max-age=31536000, immutable"
        );
        assert_eq!(subpath_response.body, b"export {};");
    }

    #[test]
    fn returns_real_asset_404_and_uses_spa_fallback_only_for_document_routes() {
        let output = TestOutput::new();
        let missing_asset = route_request(
            &request("GET", "/assets/not-found.js", "text/html"),
            &output.config("/", None),
        );
        assert_eq!(missing_asset.status, 404);
        assert_eq!(missing_asset.body, b"Not Found");

        let route = route_request(
            &request(
                "GET",
                "/settings/profile",
                "text/html,application/xhtml+xml",
            ),
            &output.config("/", None),
        );
        assert_eq!(route.status, 200);
        assert_eq!(route.body, b"<main>application</main>");

        let route_without_html_accept = route_request(
            &request("GET", "/settings/profile", "*/*"),
            &output.config("/", None),
        );
        assert_eq!(route_without_html_accept.status, 404);
    }

    #[test]
    fn rejects_outside_base_and_traversal_paths_and_redirects_missing_base_slash() {
        let output = TestOutput::new();
        let outside = route_request(
            &request("GET", "/assets/app.js", "*/*"),
            &output.config("/console/", None),
        );
        assert_eq!(outside.status, 404);

        let traversal = route_request(
            &request("GET", "/console/%2e%2e/index.html", "text/html"),
            &output.config("/console/", None),
        );
        assert_eq!(traversal.status, 404);

        let redirect = route_request(
            &request("GET", "/console", "text/html"),
            &output.config("/console/", None),
        );
        assert_eq!(redirect.status, 308);
        assert_eq!(redirect.location.as_deref(), Some("/console/"));
    }

    #[test]
    fn dev_shell_injects_reload_client_and_exposes_current_version() {
        let output = TestOutput::new();
        let config = output.config("/console/", Some(7));
        let shell = route_request(&request("GET", "/console/", "text/html"), &config);
        assert_eq!(shell.status, 200);
        assert!(String::from_utf8_lossy(&shell.body).contains("/console/__myrid_dev_client.js"));
        assert_eq!(shell.cache_control, "no-store");

        let version = route_request(
            &request("GET", "/console/__myrid_dev_version", "*/*"),
            &config,
        );
        assert_eq!(version.body, b"7");
        assert_eq!(version.cache_control, "no-store");
    }
}
