mod http;
mod watch;

use std::{
    ffi::OsString,
    net::{SocketAddr, TcpListener, ToSocketAddrs},
    path::PathBuf,
    sync::{Arc, RwLock},
};

#[derive(Debug)]
pub(crate) struct ServerOptions {
    pub(crate) project_dir: PathBuf,
    pub(crate) host: String,
    pub(crate) port: u16,
}

pub(crate) fn dev(args: impl IntoIterator<Item = OsString>) -> Result<(), String> {
    let options = parse_options(args, "dev", 3000)?;
    watch::run_dev(options)
}

pub(crate) fn preview(args: impl IntoIterator<Item = OsString>) -> Result<(), String> {
    let options = parse_options(args, "preview", 4173)?;
    let output = myrid_compiler::output_info(&options.project_dir)
        .map_err(|error| format!("{error}; preview never rebuilds output"))?;
    ensure_built_output(&output.directory)?;
    let config = Arc::new(RwLock::new(http::ServerConfig::from_output(output, None)));
    let (listener, address) = bind_listener(&options)?;
    println!("previewing existing output at http://{address}");
    http::serve(listener, config)
}

pub(crate) fn parse_options(
    args: impl IntoIterator<Item = OsString>,
    command: &str,
    default_port: u16,
) -> Result<ServerOptions, String> {
    let mut arguments = args.into_iter();
    let mut project_dir = None;
    let mut host = "127.0.0.1".to_owned();
    let mut port = default_port;
    while let Some(argument) = arguments.next() {
        match argument.to_str() {
            Some("--host") => {
                host = arguments
                    .next()
                    .ok_or_else(|| {
                        format!("usage: myrid {command} [PROJECT_DIR] [--host HOST] [--port PORT]")
                    })?
                    .into_string()
                    .map_err(|_| "host must be valid UTF-8".to_owned())?;
                if host.is_empty() {
                    return Err("host must not be empty".to_owned());
                }
            }
            Some("--port") => {
                let value = arguments
                    .next()
                    .ok_or_else(|| {
                        format!("usage: myrid {command} [PROJECT_DIR] [--host HOST] [--port PORT]")
                    })?
                    .into_string()
                    .map_err(|_| "port must be valid UTF-8".to_owned())?;
                port = value.parse().map_err(|_| {
                    format!("invalid port `{value}`; expected an integer from 0 to 65535")
                })?;
            }
            Some(value) if value.starts_with('-') => {
                return Err(format!(
                    "unknown {command} option `{value}`; expected `--host` or `--port`"
                ));
            }
            _ if project_dir.is_none() => project_dir = Some(PathBuf::from(argument)),
            _ => {
                return Err(format!(
                    "usage: myrid {command} [PROJECT_DIR] [--host HOST] [--port PORT]"
                ));
            }
        }
    }
    let project_dir = match project_dir {
        Some(path) => path,
        None => std::env::current_dir()
            .map_err(|error| format!("could not read the current directory: {error}"))?,
    };
    Ok(ServerOptions {
        project_dir,
        host,
        port,
    })
}

pub(super) fn bind_listener(options: &ServerOptions) -> Result<(TcpListener, SocketAddr), String> {
    let host = options.host.trim_matches(['[', ']']);
    let address = if host.contains(':') {
        format!("[{host}]:{}", options.port)
    } else {
        format!("{host}:{}", options.port)
    };
    let socket = address
        .to_socket_addrs()
        .map_err(|error| format!("invalid server address `{address}`: {error}"))?
        .next()
        .ok_or_else(|| format!("server address `{address}` did not resolve"))?;
    let listener = TcpListener::bind(socket)
        .map_err(|error| format!("could not bind development server to `{address}`: {error}"))?;
    let actual = listener
        .local_addr()
        .map_err(|error| format!("could not inspect development server address: {error}"))?;
    Ok((listener, actual))
}

fn ensure_built_output(output: &std::path::Path) -> Result<(), String> {
    for name in ["index.html", "manifest.json"] {
        if !output.join(name).is_file() {
            return Err(format!(
                "preview output `{}` is incomplete; run `myrid build` first",
                output.display()
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::{
        ffi::OsString,
        fs,
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };

    use super::{parse_options, preview};

    static NEXT_TEST_DIR: AtomicU64 = AtomicU64::new(0);

    fn args(values: &[&str]) -> Vec<OsString> {
        values.iter().map(OsString::from).collect()
    }

    #[test]
    fn parses_default_and_explicit_server_options() {
        let default = parse_options(args(&[]), "dev", 3000).expect("parse defaults");
        assert_eq!(default.host, "127.0.0.1");
        assert_eq!(default.port, 3000);

        let explicit = parse_options(
            args(&["examples/hello", "--host", "localhost", "--port", "8123"]),
            "preview",
            4173,
        )
        .expect("parse explicit options");
        assert_eq!(explicit.project_dir, PathBuf::from("examples/hello"));
        assert_eq!(explicit.host, "localhost");
        assert_eq!(explicit.port, 8123);
    }

    #[test]
    fn rejects_unknown_server_options_and_invalid_ports() {
        assert!(
            parse_options(args(&["--open"]), "dev", 3000)
                .expect_err("unknown option should fail")
                .contains("unknown dev option")
        );
        assert!(
            parse_options(args(&["--port", "nope"]), "dev", 3000)
                .expect_err("invalid port should fail")
                .contains("invalid port")
        );
    }

    #[test]
    fn preview_fails_without_existing_output_and_does_not_build() {
        let project = std::env::temp_dir().join(format!(
            "myrid-preview-test-{}-{}",
            std::process::id(),
            NEXT_TEST_DIR.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(project.join("src")).expect("create test project");
        fs::write(project.join("myrid.toml"), "entry = \"src/main.tsx\"\n").expect("write config");
        fs::write(
            project.join("src/main.tsx"),
            "function App() { return <main />; }",
        )
        .expect("write entry");

        let error = preview([project.clone().into_os_string()])
            .expect_err("preview must require existing output");

        assert!(error.contains("manifest.json"));
        assert!(error.contains("preview never rebuilds output"));
        assert!(!project.join("dist").exists());
        let _ = fs::remove_dir_all(project);
    }
}
