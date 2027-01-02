//! `docling-rs server` and `--server`: a run the background process takes is
//! the run the command itself would have made — the same bytes on both
//! streams, the same files, the same exit code — and one it cannot take is
//! made here. No models: the server starts with `--lazy`, and `--server only`
//! hands it documents that need none.
#![cfg(unix)]

use std::io::{Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

fn fixture(rel: &str) -> String {
    format!("{}/../../tests/data/{rel}", env!("CARGO_MANIFEST_DIR"))
}

/// A runtime directory of the test's own, and with it a server of its own.
struct Home {
    dir: PathBuf,
}

impl Home {
    fn new(name: &str) -> Self {
        // Short: a socket's path has room for about a hundred bytes.
        let dir = std::env::temp_dir().join(format!("drs-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir(&dir).unwrap();
        Self {
            dir: dir.canonicalize().unwrap(),
        }
    }

    fn started(name: &str) -> Self {
        let home = Self::new(name);
        home.start(&[]);
        home
    }

    fn start(&self, more: &[&str]) {
        let out = self.run(&[&["server", "start", "--lazy"], more].concat());
        assert!(out.status.success(), "{}", text(&out.stderr));
        assert!(text(&out.stderr).contains("started (pid "));
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_docling-rs"));
        command
            .args(args)
            .current_dir(&self.dir)
            .env("XDG_RUNTIME_DIR", &self.dir)
            .env_remove("DOCLING_RS_SERVER");
        command
    }

    fn run(&self, args: &[&str]) -> Output {
        self.command(args).output().unwrap()
    }

    fn show(&self) -> serde_json::Value {
        serde_json::from_slice(&self.run(&["server", "show", "--json"]).stdout).unwrap()
    }

    fn socket(&self) -> PathBuf {
        self.dir.join("docling-rs/server.sock")
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = self.run(&["server", "stop"]);
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn wait_until(what: &str, mut done: impl FnMut() -> bool) {
    let started = Instant::now();
    while !done() {
        assert!(started.elapsed() < Duration::from_secs(30), "{what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn start_show_stop() {
    let home = Home::new("life");
    let out = home.run(&["server", "show"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(text(&out.stdout), "not running\n");
    assert_eq!(home.show()["state"], "not running");

    home.start(&["--idle-timeout", "120"]);
    let state = home.show();
    assert_eq!(state["state"], "ready");
    assert_eq!(state["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(state["idle_timeout_secs"], 120);
    assert_eq!(state["usable_here"], true);
    // The variables it compares may hold secrets.
    assert!(state.get("setup").is_none());
    let out = home.run(&["server", "show"]);
    assert!(out.status.success());
    assert!(text(&out.stdout).starts_with("ready (pid "));

    // One is enough.
    let out = home.run(&["server", "start", "--lazy"]);
    assert!(out.status.success());
    assert!(text(&out.stderr).starts_with("already running (pid "));
    assert_eq!(home.show()["pid"], state["pid"]);

    let out = home.run(&["server", "stop"]);
    assert!(out.status.success());
    assert_eq!(text(&out.stderr), "stopped\n");
    assert!(!home.socket().exists());
    assert_eq!(
        text(&home.run(&["server", "stop"]).stderr),
        "no server is running\n"
    );
}

#[test]
fn a_run_on_the_server_is_the_run_itself() {
    let home = Home::started("same");
    let docx = fixture("docx/sources/lorem_ipsum.docx");
    let pdf = fixture("pdf/sources/normal_4pages.pdf");
    let html = fixture("html/sources/example_01.html");
    let runs: [&[&str]; 8] = [
        &[&docx],
        &["--to", "json", &docx],
        &["--to", "chunks", &html],
        &["--text-layer-only", &pdf],
        &["--text-layer-only=structured", "--to", "json", &pdf],
        // What fails fails alike: message, exit code.
        &["missing.pdf"],
        &["--from", "pdf", &docx],
        &["--output-file", "a.md", &docx, &html],
    ];
    for (n, args) in runs.iter().enumerate() {
        let here = home.run(&[&["--server", "off"], *args].concat());
        let there = home.run(&[&["--server", "only"], *args].concat());
        assert_eq!(text(&there.stderr), text(&here.stderr), "{args:?}");
        assert!(there.stdout == here.stdout, "{args:?}");
        assert_eq!(there.status.code(), here.status.code(), "{args:?}");
        assert_eq!(home.show()["conversions"], n + 1, "{args:?}");
    }
    assert_eq!(home.show()["state"], "ready");
    // One after another without a pause: the turn is free before a run ends.
    for _ in 0..50 {
        let out = home.run(&["--server", "only", &html]);
        assert!(out.status.success(), "{}", text(&out.stderr));
    }
}

#[test]
fn the_server_reads_and_writes_where_the_client_is() {
    let home = Home::started("dirs");
    for dir in ["one", "two"] {
        let dir = home.dir.join(dir);
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join("a.md"), format!("# In {}\n", dir.display())).unwrap();
        std::fs::write(dir.join("b.csv"), "x,y\n1,2\n").unwrap();
        // The umask too: `umask 077` is a promise about the files.
        let out = Command::new("sh")
            .args([
                "-c",
                "umask 077 && exec \"$0\" --server only --output out a.md b.csv",
            ])
            .arg(env!("CARGO_BIN_EXE_docling-rs"))
            .current_dir(&dir)
            .env("XDG_RUNTIME_DIR", &home.dir)
            .output()
            .unwrap();
        assert!(out.status.success(), "{}", text(&out.stderr));
        let written = dir.join("out/a.md");
        assert_eq!(
            std::fs::read_to_string(&written).unwrap().trim(),
            format!("# In {}", dir.display())
        );
        let mode = std::fs::metadata(&written).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        assert!(dir.join("out/b.md").exists());
    }

    // stdin is the client's as well.
    let mut child = home
        .command(&["--server", "only", "--from", "md", "--to", "text", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"# Piped\n").unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    assert_eq!(text(&out.stdout).trim(), "Piped");
}

#[test]
fn a_server_with_another_setup_is_not_used() {
    let home = Home::started("setup");
    let pdf = fixture("pdf/sources/normal_4pages.pdf");
    // `--output-file` past its checks would need the models; two inputs stop
    // it at the same message wherever it runs.
    let args = ["--output-file", "a.md", pdf.as_str(), pdf.as_str()];
    let secret = "s3cret";
    let out = home
        .command(&args)
        .env("DOCLING_RS_SOME_KEY", secret)
        .output()
        .unwrap();
    let stderr = text(&out.stderr);
    assert!(
        stderr.starts_with(
            "note: the running docling-rs server was not used: \
             it was started with another DOCLING_RS_SOME_KEY"
        ),
        "{stderr}"
    );
    assert!(!stderr.contains(secret));
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(home.show()["conversions"], 0);

    // Used as it is, and insisted on, it is an error.
    let out = home
        .command(&["--server", "only", &pdf])
        .env("DOCLING_RS_SOME_KEY", secret)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).starts_with("error: --server only: it was started with another"));

    // `start` replaces it.
    let old = home.show()["pid"].clone();
    let out = home
        .command(&["server", "start", "--lazy"])
        .env("DOCLING_RS_SOME_KEY", secret)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(text(&out.stderr).starts_with("replacing the running server"));
    assert_ne!(home.show()["pid"], old);
    assert_eq!(home.show()["usable_here"], false);
}

#[test]
fn the_server_option() {
    let home = Home::new("option");
    let docx = fixture("docx/sources/lorem_ipsum.docx");
    let out = home.run(&["--server", "only", &docx]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("no server is running"));
    assert!(out.stdout.is_empty());

    for (args, env) in [
        (vec!["--server", "maybe", &docx], ""),
        (vec![&*docx], "maybe"),
    ] {
        let out = home
            .command(&args)
            .env("DOCLING_RS_SERVER", env)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(text(&out.stderr).contains("\"maybe\" is not auto, start, only or off"));
    }

    // The flag wins over the variable; a document without models asks nobody.
    home.start(&[]);
    for (args, env) in [
        (vec!["--server", "off", &docx], "only"),
        (vec![&*docx], "auto"),
        (vec![&*docx], "start"),
    ] {
        let out = home
            .command(&args)
            .env("DOCLING_RS_SERVER", env)
            .output()
            .unwrap();
        assert!(out.status.success() && !out.stdout.is_empty());
        assert!(out.stderr.is_empty(), "{}", text(&out.stderr));
        assert_eq!(home.show()["conversions"], 0);
    }
}

/// A run that blocks on its stdin keeps the server busy for as long as a test
/// needs.
fn blocked_run(home: &Home) -> std::process::Child {
    let child = home
        .command(&["--server", "only", "--from", "md", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    wait_until("the run reaches the server", || {
        home.show()["state"] == "converting"
    });
    child
}

#[test]
fn a_busy_server_is_left_alone_and_stop_waits_for_it() {
    let home = Home::started("busy");
    let mut first = blocked_run(&home);
    let pdf = fixture("pdf/sources/normal_4pages.pdf");
    let out = home.run(&["--output-file", "a.md", &pdf, &pdf]);
    assert!(text(&out.stderr).starts_with("error: --output-file requires"));
    let out = home.run(&["--server", "only", &pdf]);
    assert!(text(&out.stderr).contains("busy"), "{}", text(&out.stderr));

    let stop = home
        .command(&["server", "stop"])
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    std::thread::sleep(Duration::from_millis(200));
    first.stdin.take().unwrap().write_all(b"*whole*\n").unwrap();
    let first = first.wait_with_output().unwrap();
    assert!(first.status.success(), "{}", text(&first.stderr));
    assert_eq!(text(&first.stdout).trim(), "*whole*");
    let stopped = stop.wait_with_output().unwrap();
    assert!(stopped.status.success());
    assert!(text(&stopped.stderr).ends_with("stopped\n"));
    assert_eq!(home.show()["state"], "not running");
}

#[test]
fn an_interrupted_run_ends_and_the_server_goes_on() {
    let home = Home::started("gone");
    let pid = home.show()["pid"].clone();
    let mut child = blocked_run(&home);
    let mut stdout = child.stdout.take().unwrap();
    // Keep the pipe open: only the client's death tells the server.
    let _stdin = child.stdin.take();
    child.kill().unwrap();
    child.wait().unwrap();
    // The server lets go of the client's stdout without finishing the run.
    let mut rest = Vec::new();
    stdout.read_to_end(&mut rest).unwrap();
    assert!(rest.is_empty());
    wait_until("the server comes back", || home.show()["state"] == "ready");
    let state = home.show();
    assert_eq!(state["pid"], pid);
    assert_eq!(state["usable_here"], true, "{state}");
    let out = home.run(&[
        "--server",
        "only",
        &fixture("docx/sources/lorem_ipsum.docx"),
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
}

#[test]
fn output_nobody_reads_does_not_reach_the_next_run() {
    let home = Home::started("epipe");
    let html = fixture("html/sources/wiki_duck.html");
    let mut child = home
        .command(&["--server", "only", &html])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    child.wait().unwrap();
    wait_until("the server is ready", || home.show()["state"] == "ready");
    let docx = fixture("docx/sources/lorem_ipsum.docx");
    let here = home.run(&["--server", "off", &docx]);
    let there = home.run(&["--server", "only", &docx]);
    assert!(there.stdout == here.stdout);
}

#[test]
fn an_unused_server_stops() {
    let home = Home::new("idle");
    home.start(&["--idle-timeout", "1"]);
    wait_until("it stops by itself", || {
        home.show()["state"] == "not running"
    });
    wait_until("the socket goes too", || !home.socket().exists());
}

#[test]
fn a_socket_left_by_a_crash_is_nobody() {
    let home = Home::started("crash");
    let pid = home.show()["pid"].to_string();
    assert!(Command::new("kill")
        .args(["-9", &pid])
        .status()
        .unwrap()
        .success());
    wait_until("it is dead", || home.show()["state"] == "not running");
    assert!(home.socket().exists());
    home.start(&[]);
    assert_eq!(home.show()["state"], "ready");
}

/// Anyone may have made the directory first in a shared `/tmp`.
#[test]
fn a_directory_others_can_enter_is_refused() {
    let home = Home::new("perm");
    let dir = home.dir.join("docling-rs");
    std::fs::create_dir(&dir).unwrap();
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
    let out = home.run(&["server", "start", "--lazy"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("not a directory of yours alone"));

    // Nor does a client talk to whoever listens in one.
    let listener = std::os::unix::net::UnixListener::bind(home.socket()).unwrap();
    listener.set_nonblocking(true).unwrap();
    let out = home.run(&[
        "--server",
        "only",
        &fixture("docx/sources/lorem_ipsum.docx"),
    ]);
    assert!(text(&out.stderr).contains("no server is running"));
    if let Ok((mut peer, _)) = listener.accept() {
        let mut got = Vec::new();
        peer.set_nonblocking(false).unwrap();
        peer.read_to_end(&mut got).unwrap();
        assert!(got.is_empty());
    }
}

/// Garbage on the socket ends that connection, not the server.
#[test]
fn a_stray_writer_does_no_harm() {
    let home = Home::started("stray");
    for garbage in [
        &b"GET / HTTP/1.1\r\n\r\n"[..],
        b"D\xff\xff\xff\xff",
        b"D\0\0\0\x02{}",
        b"",
    ] {
        let mut stream = UnixStream::connect(home.socket()).unwrap();
        stream.write_all(garbage).unwrap();
        stream.shutdown(std::net::Shutdown::Write).unwrap();
        let _ = stream.read_to_end(&mut Vec::new());
    }
    assert_eq!(home.show()["state"], "ready");
}

#[test]
fn usage_errors() {
    let home = Home::new("usage");
    for args in [
        &["server"][..],
        &["server", "restart"],
        &["server", "stop", "--json"],
        &["server", "start", "--idle-timeout", "soon"],
    ] {
        let out = home.run(args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(text(&out.stderr).contains("usage: docling-rs server start"));
    }
    let out = home.run(&["server", "--help"]);
    assert!(out.status.success() && text(&out.stdout).contains("--idle-timeout"));
    assert!(!Path::new(&home.socket()).exists());
}
