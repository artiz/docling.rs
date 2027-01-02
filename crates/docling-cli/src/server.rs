//! `docling-rs server start|show|stop`: a background process that keeps the
//! PDF and image models loaded, so a run of the command line tool does not
//! pay for loading them again.
//!
//! **What travels.** Not a document: the client sends its command line, its
//! working directory and its own stdin, stdout and stderr — the file
//! descriptors, over a Unix socket — and the server runs
//! [`crate::convert`] on them, the very function the client would have run.
//! The output is the same by construction: every flag, every format, files
//! written beside the source, the progress bar on the terminal. The client
//! waits for the exit code. Sending the converted document back instead would
//! have needed a wire form of the whole document model and a second
//! implementation of everything around it.
//!
//! **One run at a time.** Standard streams and the working directory belong
//! to the process, and the models take turns anyway. A run that finds the
//! server busy converts in its own process, as it would without a server.
//!
//! **When the server is the wrong one.** It answers only a client that would
//! have got the same result: the same binary, the same `DOCLING_*` (and
//! related) variables, the same model files seen from the client's directory.
//! Otherwise it declines with the reason and the client converts itself.
//!
//! **When a run ends badly** — the client is gone (Ctrl-C), the conversion
//! panicked — the server replaces itself with a fresh copy (`exec`): a
//! conversion cannot be cancelled from outside, and nothing a broken run left
//! behind may reach the next client.
//!
//! **Who may talk to it.** The socket lies in a directory only the user can
//! enter, and both sides check that before using it.
//!
//! Unix only: handing over the standard streams has no counterpart in `std`
//! on Windows, where `docling-rs serve` is the way to keep models loaded.

use std::process::ExitCode;

pub const HELP: &str = "\
Keep the PDF and image models loaded in a background process. While it runs,
docling-rs hands it the runs that need those models (see --server).

  start      start it, and wait until the models are loaded
  show       whether it runs, since when, and what it did (exit 1: not running)
  stop       stop it, once a conversion in progress is done

START
  --idle-timeout SECS     stop after SECS without a conversion (default: 3600;
                          0 = never)
  --lazy                  load the models on the first run that needs them, not
                          now
  --foreground            stay in the terminal instead of the background, for a
                          service manager

SHOW
  --json                  the same as JSON

  -h, --help              print this help";

/// `--server` / `DOCLING_RS_SERVER`: whether a run may use the server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Use {
    /// The one that is running, if any.
    Auto,
    /// Start one first when none is.
    Start,
    /// Nothing else: an error when it cannot take the run.
    Only,
    Off,
}

impl Use {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value.trim() {
            "auto" => Ok(Self::Auto),
            "start" => Ok(Self::Start),
            "only" => Ok(Self::Only),
            "off" => Ok(Self::Off),
            other => Err(format!("{other:?} is not auto, start, only or off")),
        }
    }

    pub fn from_env() -> Result<Self, String> {
        match docling_core::env::nonempty("DOCLING_RS_SERVER") {
            Some(value) => Self::parse(&value),
            None => Ok(Self::Auto),
        }
    }
}

fn usage(err: &str) -> ExitCode {
    eprintln!("error: {err}");
    eprintln!("usage: docling-rs server start [--idle-timeout SECS] [--lazy] [--foreground] | show [--json] | stop");
    ExitCode::from(2)
}

#[cfg(unix)]
pub use unix::{convert, pipeline, repeat_warnings, run};

#[cfg(not(unix))]
pub use other::{convert, pipeline, repeat_warnings, run};

#[cfg(not(unix))]
mod other {
    use super::*;

    const WHY: &str = "the background server needs a Unix system (Linux, macOS); \
                       `docling-rs serve` keeps the models loaded behind an HTTP API";

    pub fn run(args: Vec<String>) -> ExitCode {
        if args.iter().any(|a| a == "--help" || a == "-h") {
            println!("{HELP}");
            return ExitCode::SUCCESS;
        }
        if args.is_empty() {
            return usage("server needs start, show or stop");
        }
        eprintln!("error: {WHY}");
        ExitCode::FAILURE
    }

    pub fn convert(wanted: Use, _loads_models: bool, _args: &[String]) -> Option<ExitCode> {
        match wanted {
            Use::Auto | Use::Off => None,
            Use::Start => {
                eprintln!("note: {WHY}; converting here");
                None
            }
            Use::Only => {
                eprintln!("error: --server only: {WHY}");
                Some(ExitCode::FAILURE)
            }
        }
    }

    pub fn pipeline(_opts: &docling::ConvertOptions) -> docling::WarmPipeline {
        docling::WarmPipeline::new()
    }

    pub fn repeat_warnings(_opts: &docling::ConvertOptions) {}
}

#[cfg(unix)]
mod unix {
    use std::io::{self, IoSlice, IoSliceMut, Read, Seek, Write};
    use std::mem::MaybeUninit;
    use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
    use std::os::unix::fs::{DirBuilderExt, MetadataExt};
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::os::unix::process::CommandExt;
    use std::path::{Path, PathBuf};
    use std::process::{Command, ExitCode, Stdio};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    use rustix::net::{
        RecvAncillaryBuffer, RecvAncillaryMessage, RecvFlags, SendAncillaryBuffer,
        SendAncillaryMessage, SendFlags,
    };
    use serde_json::{json, Value};

    use super::{usage, Use, HELP};

    const DEFAULT_IDLE_SECS: u64 = 3600;

    /// A request is a command line, a few variables and paths; the limit keeps
    /// a stray writer from making the server allocate at will.
    const MAX_REQUEST: u32 = 64 << 20;

    // --- what both sides agree on -------------------------------------------

    /// The directory of the socket, its lock and its log: under
    /// `$XDG_RUNTIME_DIR`, else one per user in the temporary directory.
    fn runtime_dir() -> PathBuf {
        match docling_core::env::nonempty("XDG_RUNTIME_DIR").map(PathBuf::from) {
            Some(dir) if dir.is_absolute() => dir.join("docling-rs"),
            _ => std::env::temp_dir()
                .join(format!("docling-rs-{}", rustix::process::getuid().as_raw())),
        }
    }

    /// Whether `dir` is a directory of this user that nobody else can enter.
    /// In a shared `/tmp` anyone could have made one of this name first, and
    /// a client would hand its files to whoever listens there.
    fn check_private(dir: &Path) -> io::Result<()> {
        let meta = std::fs::symlink_metadata(dir)?;
        if meta.is_dir()
            && meta.uid() == rustix::process::getuid().as_raw()
            && meta.mode() & 0o077 == 0
        {
            return Ok(());
        }
        Err(io::Error::other(format!(
            "{} is not a directory of yours alone (mode 0700)",
            dir.display()
        )))
    }

    fn make_runtime_dir() -> io::Result<PathBuf> {
        let dir = runtime_dir();
        match std::fs::DirBuilder::new().mode(0o700).create(&dir) {
            Err(e) if e.kind() != io::ErrorKind::AlreadyExists => Err(io::Error::new(
                e.kind(),
                format!("creating {}: {e}", dir.display()),
            )),
            _ => check_private(&dir).map(|()| dir),
        }
    }

    fn connect() -> io::Result<UnixStream> {
        let dir = runtime_dir();
        let stream = UnixStream::connect(dir.join("server.sock"))?;
        check_private(&dir)?;
        Ok(stream)
    }

    fn write_message(mut to: &UnixStream, message: &Value) -> io::Result<()> {
        let body = message.to_string();
        let len = u32::try_from(body.len())
            .ok()
            .filter(|n| *n <= MAX_REQUEST)
            .ok_or_else(|| io::Error::other("the command line is too long to send"))?;
        to.write_all(&len.to_be_bytes())?;
        to.write_all(body.as_bytes())
    }

    fn read_message(mut from: &UnixStream) -> io::Result<Value> {
        let mut len = [0; 4];
        from.read_exact(&mut len)?;
        let len = u32::from_be_bytes(len);
        if len > MAX_REQUEST {
            return Err(io::Error::other("the message is too long"));
        }
        let mut body = vec![0; len as usize];
        from.read_exact(&mut body)?;
        serde_json::from_slice(&body).map_err(io::Error::from)
    }

    /// A request starts with one byte that carries the client's standard
    /// streams, or none.
    fn send_streams(to: &UnixStream, streams: &[BorrowedFd<'_>]) -> io::Result<()> {
        let mut space = [MaybeUninit::uninit(); rustix::cmsg_space!(ScmRights(3))];
        let mut control = SendAncillaryBuffer::new(&mut space);
        if !streams.is_empty() && !control.push(SendAncillaryMessage::ScmRights(streams)) {
            return Err(io::Error::other(
                "the standard streams do not fit a message",
            ));
        }
        rustix::net::sendmsg(to, &[IoSlice::new(b"D")], &mut control, SendFlags::empty())?;
        Ok(())
    }

    fn receive_streams(from: &UnixStream) -> io::Result<Vec<OwnedFd>> {
        let mut space = [MaybeUninit::uninit(); rustix::cmsg_space!(ScmRights(3))];
        let mut control = RecvAncillaryBuffer::new(&mut space);
        let mut byte = [0];
        let got = rustix::net::recvmsg(
            from,
            &mut [IoSliceMut::new(&mut byte)],
            &mut control,
            RecvFlags::empty(),
        )?;
        let mut streams = Vec::new();
        for message in control.drain() {
            if let RecvAncillaryMessage::ScmRights(fds) = message {
                streams.extend(fds);
            }
        }
        if got.bytes != 1 || byte != *b"D" {
            return Err(io::Error::other("not a docling-rs client"));
        }
        for fd in &streams {
            // Linux and macOS alike hand them over without close-on-exec.
            rustix::io::fcntl_setfd(fd, rustix::io::FdFlags::CLOEXEC)?;
        }
        Ok(streams)
    }

    /// What decides a conversion besides its command line and its files: the
    /// binary, the variables it reads, the tools on the path, the models.
    /// Two processes with the same setup give the same output.
    fn setup() -> Value {
        let exe = std::env::current_exe().unwrap_or_default();
        let build = std::fs::metadata(&exe)
            .map(|m| format!("{} {}.{:09}", m.len(), m.mtime(), m.mtime_nsec()))
            .unwrap_or_default();
        let variables: serde_json::Map<String, Value> = std::env::vars_os()
            .filter_map(|(name, value)| {
                let name = name.to_str()?;
                is_relevant(name).then(|| (name.to_string(), json!(value.to_string_lossy())))
            })
            .collect();
        let path = std::env::var_os("PATH").unwrap_or_default();
        let tool = |name: &str| {
            std::env::split_paths(&path)
                .map(|dir| dir.join(name))
                .find(|file| file.is_file())
        };
        let mut models = docling::model_inventory();
        models.extend(docling::optional_model_inventory());
        let models: serde_json::Map<String, Value> = models
            .iter()
            .map(|m| {
                let file = std::fs::canonicalize(&m.path).ok();
                let changed = file
                    .as_ref()
                    .and_then(|f| std::fs::metadata(f).ok())
                    .map(|m| format!("{}.{:09}", m.mtime(), m.mtime_nsec()));
                (m.stage.to_string(), json!([file, m.bytes, changed]))
            })
            .collect();
        json!({
            "version": env!("CARGO_PKG_VERSION"),
            "build": build,
            "variables": variables,
            "tools": {"tesseract": tool("tesseract"), "ffmpeg": tool("ffmpeg")},
            "models": models,
        })
    }

    fn is_relevant(variable: &str) -> bool {
        const PREFIXES: [&str; 8] = [
            "DOCLING",
            "PDFIUM_",
            "ORT_",
            "CUDA_",
            "NVIDIA_",
            "OMP_",
            "TESSDATA",
            "SSL_CERT_",
        ];
        const NAMES: [&str; 11] = [
            "HOME",
            "TMPDIR",
            "XDG_CACHE_HOME",
            "LD_LIBRARY_PATH",
            "NO_COLOR",
            "HTTP_PROXY",
            "HTTPS_PROXY",
            "ALL_PROXY",
            "NO_PROXY",
            "PLAYWRIGHT_BROWSERS_PATH",
            "TZ",
        ];
        variable != "DOCLING_RS_SERVER"
            && (PREFIXES.iter().any(|p| variable.starts_with(p))
                || NAMES.iter().any(|n| variable.eq_ignore_ascii_case(n)))
    }

    /// Why a server with the setup `ours` must not run a client with `theirs`.
    /// Names what differs; a variable's value may be a secret and is not said.
    fn mismatch(ours: &Value, theirs: &Value) -> Option<String> {
        if ours["version"] != theirs["version"] || ours["build"] != theirs["build"] {
            return Some(format!(
                "it runs another build of docling-rs ({})",
                ours["version"].as_str().unwrap_or("unknown")
            ));
        }
        let differs = |part: &str| {
            let names = |v: &Value| -> Vec<String> {
                let fields = v[part].as_object();
                fields.map_or_else(Vec::new, |o| o.keys().cloned().collect())
            };
            let mut all = names(ours);
            all.extend(names(theirs));
            all.into_iter()
                .find(|n| ours[part].get(n) != theirs[part].get(n))
        };
        if let Some(name) = differs("variables") {
            return Some(format!("it was started with another {name}"));
        }
        if let Some(name) = differs("tools") {
            return Some(format!("it found another {name} on its PATH"));
        }
        differs("models").map(|name| {
            format!("it uses other model files than this directory ({name}); `docling-rs doctor` shows where they are looked for")
        })
    }

    // --- the client ---------------------------------------------------------

    /// What became of a run offered to the server.
    enum Offer {
        Done(u8),
        /// It was started with something else than this run has.
        Mismatch(String),
        Declined(String),
        Busy,
        NotRunning,
    }

    /// Run `args` on the server and return its exit code, or `None` for the
    /// caller to convert itself.
    pub fn convert(wanted: Use, loads_models: bool, args: &[String]) -> Option<ExitCode> {
        let offered = match wanted {
            Use::Off => return None,
            // A run that loads no model has nothing to gain.
            Use::Auto | Use::Start if !loads_models => return None,
            Use::Start => match ensure_started() {
                Ok(()) => offer(args),
                Err(e) => {
                    eprintln!("note: the server did not start ({e}); converting here");
                    return None;
                }
            },
            Use::Auto | Use::Only => offer(args),
        };
        let why = match offered {
            Ok(Offer::Done(code)) => return Some(ExitCode::from(code)),
            Ok(Offer::NotRunning) if wanted != Use::Only => return None,
            Ok(Offer::NotRunning) => {
                "no server is running (`docling-rs server start` starts one)".to_string()
            }
            Ok(Offer::Busy) if wanted != Use::Only => {
                docling_core::debug_log!("docling-rs: the server is busy; converting here");
                return None;
            }
            Ok(Offer::Busy) => "the server is busy with another conversion".to_string(),
            Ok(Offer::Mismatch(why)) if wanted != Use::Only => {
                eprintln!(
                    "note: the running docling-rs server was not used: {why}; \
                     `docling-rs server start` replaces it"
                );
                return None;
            }
            Ok(Offer::Mismatch(why) | Offer::Declined(why)) => why,
            // The run was on its way: part of its output may be out already,
            // so it must not be done twice.
            Err(e) => {
                eprintln!(
                    "error: the server stopped during the conversion ({e}); \
                     `--server off` converts without it"
                );
                return Some(ExitCode::FAILURE);
            }
        };
        if wanted == Use::Only {
            eprintln!("error: --server only: {why}");
            return Some(ExitCode::FAILURE);
        }
        eprintln!("note: the running docling-rs server was not used: {why}");
        None
    }

    /// `Err` only once the server has taken the run.
    fn offer(args: &[String]) -> io::Result<Offer> {
        let Ok(stream) = connect() else {
            return Ok(Offer::NotRunning);
        };
        let request = match std::env::current_dir()
            .ok()
            .as_deref()
            .and_then(Path::to_str)
        {
            Some(dir) => json!({
                "do": "convert",
                "args": args,
                "dir": dir,
                "umask": current_umask().bits(),
                "setup": setup(),
            }),
            None => return Ok(Offer::Declined("this directory has no UTF-8 name".into())),
        };
        let (stdin, stdout, stderr) = (io::stdin(), io::stdout(), io::stderr());
        let streams = [stdin.as_fd(), stdout.as_fd(), stderr.as_fd()];
        let answer = send_streams(&stream, &streams)
            .and_then(|()| write_message(&stream, &request))
            .and_then(|()| read_message(&stream));
        // Gone before it took the run: as if it had not been there.
        let Ok(answer) = answer else {
            return Ok(Offer::NotRunning);
        };
        if answer["busy"] == true {
            return Ok(Offer::Busy);
        }
        if let Some(why) = answer["mismatch"].as_str() {
            return Ok(Offer::Mismatch(why.to_string()));
        }
        if let Some(why) = answer["declined"].as_str() {
            return Ok(Offer::Declined(why.to_string()));
        }
        let code = read_message(&stream)?["exit"].as_u64();
        Ok(Offer::Done(
            code.and_then(|c| u8::try_from(c).ok()).unwrap_or(1),
        ))
    }

    /// The process's umask, which can only be read by setting it. Nothing
    /// else runs in this process yet.
    fn current_umask() -> rustix::fs::Mode {
        let mask = rustix::process::umask(rustix::fs::Mode::empty());
        rustix::process::umask(mask);
        mask
    }

    fn ask(what: &str) -> io::Result<Value> {
        let stream = connect()?;
        send_streams(&stream, &[])?;
        write_message(&stream, &json!({"do": what}))?;
        read_message(&stream)
    }

    pub fn run(args: Vec<String>) -> ExitCode {
        let mut args = args.into_iter();
        let Some(command) = args.next() else {
            return usage("server needs start, show or stop");
        };
        let (mut idle, mut lazy) = (DEFAULT_IDLE_SECS, false);
        let (mut foreground, mut detached, mut as_json) = (false, false, false);
        if command == "--help" || command == "-h" {
            println!("{HELP}");
            return ExitCode::SUCCESS;
        }
        while let Some(arg) = args.next() {
            match (command.as_str(), arg.as_str()) {
                (_, "--help" | "-h") => {
                    println!("{HELP}");
                    return ExitCode::SUCCESS;
                }
                ("start", "--idle-timeout") => match args.next().map(|v| v.trim().parse()) {
                    Some(Ok(secs)) => idle = secs,
                    _ => return usage("--idle-timeout needs a number of seconds (0 = never)"),
                },
                ("start", "--lazy") => lazy = true,
                ("start", "--foreground") => foreground = true,
                // What `start` runs itself with.
                ("start", "--detached") => (foreground, detached) = (true, true),
                ("show", "--json") => as_json = true,
                (_, other) => return usage(&format!("server {command} takes no {other:?}")),
            }
        }
        let done = match command.as_str() {
            "start" if foreground => serve(idle, lazy, detached).map(|()| ExitCode::SUCCESS),
            "start" => start(idle, lazy),
            "show" => return show(as_json),
            "stop" => stop().map(|was| {
                eprintln!(
                    "{}",
                    if was {
                        "stopped"
                    } else {
                        "no server is running"
                    }
                );
                ExitCode::SUCCESS
            }),
            other => return usage(&format!("server has no command {other:?}")),
        };
        done.unwrap_or_else(|e| {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        })
    }

    fn start(idle: u64, lazy: bool) -> io::Result<ExitCode> {
        if let Ok(state) = ask("show") {
            let Some(why) = mismatch(&state["setup"], &setup()) else {
                eprintln!("already running (pid {})", state["pid"]);
                return Ok(ExitCode::SUCCESS);
            };
            eprintln!("replacing the running server: {why}");
            stop()?;
        }
        let state = launch(idle, lazy)?;
        match state["load_secs"].as_f64() {
            Some(secs) => eprintln!(
                "started (pid {}), models loaded in {secs:.1}s",
                state["pid"]
            ),
            None => eprintln!("started (pid {})", state["pid"]),
        }
        // No TableFormer, say: better read now than in the first run.
        eprint!("{}", state["warnings"].as_str().unwrap_or_default());
        Ok(ExitCode::SUCCESS)
    }

    fn ensure_started() -> io::Result<()> {
        if connect().is_err() {
            launch(DEFAULT_IDLE_SECS, false)?;
        }
        Ok(())
    }

    /// Start a server in the background and wait for its models.
    fn launch(idle: u64, lazy: bool) -> io::Result<Value> {
        let log_path = make_runtime_dir()?.join("server.log");
        let log = std::fs::File::options()
            .create(true)
            .append(true)
            .open(&log_path)?;
        log.set_len(0)?;
        let mut child = Command::new(std::env::current_exe()?)
            .args(["server", "start", "--detached", "--idle-timeout"])
            .arg(idle.to_string())
            .args(lazy.then_some("--lazy"))
            .stdin(Stdio::null())
            .stdout(log.try_clone()?)
            .stderr(log)
            .spawn()?;
        loop {
            std::thread::sleep(Duration::from_millis(20));
            // Another `start` may have won the race; its server will do.
            if let Ok(state) = ask("show") {
                if state["state"] != "loading" {
                    return Ok(state);
                }
            } else if let Some(status) = child.try_wait()? {
                let said = std::fs::read_to_string(&log_path).unwrap_or_default();
                let said = said.trim().trim_start_matches("error: ");
                return Err(io::Error::other(if said.is_empty() {
                    format!("the server ended at once ({status})")
                } else {
                    said.to_string()
                }));
            }
        }
    }

    /// Stop the server and wait until it is gone; `false` when none ran.
    fn stop() -> io::Result<bool> {
        let Ok(stream) = connect() else {
            return Ok(false);
        };
        send_streams(&stream, &[])?;
        write_message(&stream, &json!({"do": "stop"}))?;
        if read_message(&stream)?["waiting"] == true {
            eprintln!("waiting for the conversion in progress");
        }
        // The server holds the connection until it ends.
        let _ = (&stream).read(&mut [0]);
        Ok(true)
    }

    fn show(as_json: bool) -> ExitCode {
        let Ok(mut state) = ask("show") else {
            if as_json {
                println!("{}", json!({"state": "not running"}));
            } else {
                println!("not running");
            }
            return ExitCode::FAILURE;
        };
        let unusable = mismatch(&state["setup"], &setup());
        // The variables' values stay between the two processes.
        let setup = state["setup"].take();
        state["usable_here"] = json!(unusable.is_none());
        state["why_not"] = json!(unusable);
        if let Some(fields) = state.as_object_mut() {
            fields.remove("setup");
            fields.insert("version".into(), setup["version"].clone());
        }
        if as_json {
            println!("{state:#}");
            return ExitCode::SUCCESS;
        }
        let secs = |key: &str| state[key].as_u64().unwrap_or_default();
        println!(
            "{} (pid {}), docling-rs {}, up {}",
            state["state"].as_str().unwrap_or("running"),
            state["pid"],
            state["version"].as_str().unwrap_or_default(),
            duration(secs("up_secs")),
        );
        println!("  conversions   {}", state["conversions"]);
        match state["load_secs"].as_f64() {
            Some(secs) => println!("  models        loaded in {secs:.1}s"),
            None => println!("  models        on first use"),
        }
        if let Some(bytes) = state["memory_bytes"].as_u64() {
            println!("  memory        {} MB", bytes >> 20);
        }
        match secs("idle_timeout_secs") {
            0 => println!("  idle timeout  never"),
            n => println!(
                "  idle timeout  {}, unused for {}",
                duration(n),
                duration(secs("idle_secs"))
            ),
        }
        println!(
            "  socket        {}",
            state["socket"].as_str().unwrap_or_default()
        );
        println!(
            "  log           {}",
            state["log"].as_str().unwrap_or_default()
        );
        if let Some(why) = &unusable {
            println!("  not used by runs from here: {why}");
        }
        ExitCode::SUCCESS
    }

    fn duration(secs: u64) -> String {
        match secs {
            0..60 => format!("{secs}s"),
            60..3600 => format!("{}m {}s", secs / 60, secs % 60),
            _ => format!("{}h {}m", secs / 3600, secs / 60 % 60),
        }
    }

    // --- the server ---------------------------------------------------------

    struct Loaded {
        pipeline: docling::WarmPipeline,
        /// What loading the models printed.
        warnings: String,
    }

    static LOADED: OnceLock<Loaded> = OnceLock::new();

    /// The pipeline for this process's converters: the loaded one in the
    /// server, an empty one — a run's own — everywhere else, and for a run on
    /// the text layer alone, which would trade the models for nothing. A run
    /// with other model switches (`--no-ocr`, an enrichment) rebuilds the
    /// loaded one, so the server is warm for what was last asked of it.
    pub fn pipeline(opts: &docling::ConvertOptions) -> docling::WarmPipeline {
        match LOADED.get() {
            Some(loaded) if !opts.pipeline_switches().text_layer_only => loaded.pipeline.clone(),
            _ => docling::WarmPipeline::new(),
        }
    }

    /// Say again what loading the models said (no TableFormer: geometric
    /// tables), to a run that finds them loaded and would have read it from
    /// its own load — one that leaves a stage out would not have.
    pub fn repeat_warnings(opts: &docling::ConvertOptions) {
        let switches = opts.pipeline_switches();
        if switches.no_ocr || switches.no_table_former || switches.geometric_tables {
            return;
        }
        if let Some(loaded) = LOADED.get() {
            if loaded.pipeline.is_loaded_with(switches) {
                eprint!("{}", loaded.warnings);
            }
        }
    }

    struct Server {
        /// Held by the run in progress — and by the loading before the first.
        turn: Mutex<()>,
        status: Mutex<Status>,
        setup: Value,
        idle: u64,
        socket: PathBuf,
        log: PathBuf,
        exe: PathBuf,
        /// Where it was started: the model files were looked up from here,
        /// and a restart looks again.
        dir: PathBuf,
        umask: rustix::fs::Mode,
        /// The server's own stdout and stderr, back in place between runs.
        own_output: [OwnedFd; 2],
        stopping: AtomicBool,
    }

    struct Status {
        loading: bool,
        converting: bool,
        load_secs: Option<f64>,
        conversions: u64,
        started: SystemTime,
        last_used: Instant,
    }

    fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
        mutex.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// `server start --foreground`, and what runs in the background.
    fn serve(idle: u64, lazy: bool, detached: bool) -> io::Result<()> {
        if detached {
            // Out of the terminal's session: its Ctrl-C and its closing are
            // not for the server, and reading a client's terminal from
            // another process group of the same session would stop it.
            // Already a session leader after an `exec` of its own.
            let _ = rustix::process::setsid();
        }
        let dir = make_runtime_dir()?;
        // The lock is the truth about who serves: it goes with the process,
        // where a socket file outlives a crash.
        let lock_file = std::fs::File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(dir.join("server.lock"))?;
        // A server that was just told to stop may hold it a moment longer.
        let asked = Instant::now();
        while lock_file.try_lock().is_err() {
            if asked.elapsed() > Duration::from_secs(1) {
                return Err(io::Error::other("another server is running"));
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let socket = dir.join("server.sock");
        let _ = std::fs::remove_file(&socket);
        let listener = UnixListener::bind(&socket).map_err(|e| {
            io::Error::new(e.kind(), format!("listening on {}: {e}", socket.display()))
        })?;
        // Before the next line sets a variable of its own.
        let setup = setup();
        // A long-lived process, as `serve` (#263) and `mcp` (#669).
        if std::env::var_os("DOCLING_RS_NO_ARENA").is_none() {
            std::env::set_var("DOCLING_RS_NO_ARENA", "1");
        }
        docling::memory::pin_mmap_threshold();
        let server = Arc::new(Server {
            turn: Mutex::default(),
            status: Mutex::new(Status {
                loading: true,
                converting: false,
                load_secs: None,
                conversions: 0,
                started: SystemTime::now(),
                last_used: Instant::now(),
            }),
            setup,
            idle,
            log: dir.join("server.log"),
            exe: std::env::current_exe()?,
            dir: std::env::current_dir()?,
            umask: current_umask(),
            own_output: [
                rustix::io::fcntl_dupfd_cloexec(io::stdout(), 3)?,
                rustix::io::fcntl_dupfd_cloexec(io::stderr(), 3)?,
            ],
            socket,
            stopping: AtomicBool::new(false),
        });
        // Load with the turn taken: a run that arrives meanwhile waits for
        // the models instead of loading them a second time.
        let loading = {
            let server = Arc::clone(&server);
            let (taken, is_taken) = std::sync::mpsc::channel();
            let thread = std::thread::spawn(move || {
                let turn = lock(&server.turn);
                let _ = taken.send(());
                server.load(turn, lazy);
            });
            let _ = is_taken.recv();
            thread
        };
        {
            let server = Arc::clone(&server);
            std::thread::spawn(move || {
                // `load` ends the process itself when the models do not.
                if loading.join().is_err() {
                    server.exit(1);
                }
                server.watch_idle();
            });
        }
        for stream in listener.incoming() {
            let Ok(stream) = stream else { continue };
            let server = Arc::clone(&server);
            std::thread::spawn(move || {
                if let Err(e) = server.answer(stream) {
                    server.say(&format!("a client went away: {e}"));
                }
            });
        }
        drop(lock_file);
        Ok(())
    }

    impl Server {
        fn load(&self, _turn: MutexGuard<'_, ()>, lazy: bool) {
            let started = Instant::now();
            let pipeline = docling::WarmPipeline::new();
            let mut printed = unnamed_file();
            let loaded = {
                // The loaders print their warnings; keep a copy.
                let captured = printed
                    .as_ref()
                    .is_some_and(|file| rustix::stdio::dup2_stderr(file).is_ok());
                let loaded = match lazy {
                    false => pipeline.warm_up(docling::PipelineSwitches::default()),
                    true => Ok(()),
                };
                if captured {
                    let _ = rustix::stdio::dup2_stderr(&self.own_output[1]);
                }
                loaded
            };
            let mut warnings = String::new();
            if let Some(file) = &mut printed {
                let _ = file.rewind();
                let _ = file.read_to_string(&mut warnings);
                self.say(warnings.trim_end());
            }
            if let Err(e) = loaded {
                eprintln!("error: {e}");
                self.exit(1);
            }
            let _ = LOADED.set(Loaded { pipeline, warnings });
            let mut status = lock(&self.status);
            status.loading = false;
            status.load_secs = (!lazy).then(|| started.elapsed().as_secs_f64());
            status.last_used = Instant::now();
        }

        /// A line in the server's own log, whoever's stderr is in place.
        fn say(&self, line: &str) {
            if !line.is_empty() {
                let _ = rustix::io::write(&self.own_output[1], format!("{line}\n").as_bytes());
            }
        }

        fn exit(&self, code: i32) -> ! {
            let _ = std::fs::remove_file(&self.socket);
            std::process::exit(code)
        }

        /// Stop after `idle` seconds without a run.
        fn watch_idle(&self) {
            if self.idle == 0 {
                return;
            }
            loop {
                let unused = lock(&self.status).last_used.elapsed();
                let Some(left) = Duration::from_secs(self.idle).checked_sub(unused) else {
                    // Busy is not idle; `last_used` moves when the run ends.
                    if let Ok(_turn) = self.turn.try_lock() {
                        self.say(&format!("unused for {}s: stopping", self.idle));
                        self.exit(0);
                    }
                    std::thread::sleep(Duration::from_secs(1));
                    continue;
                };
                std::thread::sleep(left.max(Duration::from_millis(50)));
            }
        }

        fn answer(&self, stream: UnixStream) -> io::Result<()> {
            let streams = receive_streams(&stream)?;
            let request = read_message(&stream)?;
            match request["do"].as_str() {
                Some("show") => write_message(&stream, &self.describe()),
                Some("stop") => {
                    self.stopping.store(true, Ordering::Relaxed);
                    let waiting = self.turn.try_lock().is_err();
                    write_message(&stream, &json!({"waiting": waiting}))?;
                    let _turn = lock(&self.turn);
                    self.say("stopped");
                    self.exit(0)
                }
                Some("convert") => self.convert(&stream, streams, &request),
                _ => Err(io::Error::other("unknown request")),
            }
        }

        fn describe(&self) -> Value {
            let status = lock(&self.status);
            json!({
                "state": match (status.loading, status.converting) {
                    (true, _) => "loading",
                    (_, true) => "converting",
                    _ => "ready",
                },
                "pid": std::process::id(),
                "started": status.started.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()),
                "up_secs": status.started.elapsed().map_or(0, |d| d.as_secs()),
                "load_secs": status.load_secs,
                "conversions": status.conversions,
                "idle_timeout_secs": self.idle,
                "idle_secs": status.last_used.elapsed().as_secs(),
                "memory_bytes": resident_bytes(),
                "socket": self.socket,
                "log": self.log,
                "warnings": LOADED.get().map(|l| &l.warnings),
                "setup": self.setup,
            })
        }

        fn convert(
            &self,
            stream: &UnixStream,
            streams: Vec<OwnedFd>,
            request: &Value,
        ) -> io::Result<()> {
            if let Some(why) = mismatch(&self.setup, &request["setup"]) {
                return write_message(stream, &json!({"mismatch": why}));
            }
            let loading = lock(&self.status).loading;
            let turn = match self.turn.try_lock() {
                _ if self.stopping.load(Ordering::Relaxed) => None,
                Ok(turn) => Some(turn),
                Err(std::sync::TryLockError::Poisoned(p)) => Some(p.into_inner()),
                Err(_) if loading => Some(lock(&self.turn)),
                Err(_) => None,
            };
            let Some(turn) = turn else {
                return write_message(stream, &json!({"busy": true}));
            };
            let args: Option<Vec<String>> = serde_json::from_value(request["args"].clone()).ok();
            let (Some(args), [stdin, stdout, stderr]) = (args, &streams[..]) else {
                return Err(io::Error::other("an incomplete request"));
            };
            let dir = request["dir"].as_str().unwrap_or_default();
            if let Err(e) = std::env::set_current_dir(dir) {
                return write_message(stream, &json!({"declined": format!("{dir}: {e}")}));
            }
            write_message(stream, &json!({"accepted": true}))?;
            lock(&self.status).converting = true;

            // A client that hangs up before its exit code was interrupted.
            let finished = Arc::new(AtomicBool::new(false));
            let hung_up = {
                let (stream, finished) = (stream.try_clone()?, Arc::clone(&finished));
                move |server: &Server| {
                    let _ = (&stream).read(&mut [0]);
                    if !finished.load(Ordering::SeqCst) {
                        server.say("a run was interrupted");
                        server.start_over();
                    }
                }
            };

            let umask = request["umask"].as_u64().unwrap_or(0o022);
            rustix::process::umask(rustix::fs::Mode::from_raw_mode(umask as _));
            let ended = std::thread::scope(|scope| -> io::Result<(u8, bool)> {
                rustix::stdio::dup2_stdin(stdin)?;
                rustix::stdio::dup2_stdout(stdout)?;
                rustix::stdio::dup2_stderr(stderr)?;
                let null = std::fs::File::options()
                    .read(true)
                    .write(true)
                    .open("/dev/null")?;
                scope.spawn(|| hung_up(self));
                docling_core::warning::next_command();
                // A thread of its own: what conversions keep per thread
                // starts empty, as in a new process. The stack is a main
                // thread's.
                let ran = std::thread::Builder::new()
                    .stack_size(8 << 20)
                    .spawn_scoped(scope, || crate::convert(args, true))
                    .and_then(|run| run.join().map_err(|_| io::Error::other("panicked")));
                // `… | head`: what the client's stdout no longer takes goes
                // nowhere, as at the end of a process, and not to the next.
                let flushed = io::stdout().flush().is_ok()
                    || (rustix::stdio::dup2_stdout(&null).is_ok() && io::stdout().flush().is_ok());
                let (code, whole) = match ran {
                    Ok(code) => (exit_status(code), flushed),
                    Err(_) => (101, false),
                };
                let _ = rustix::stdio::dup2_stdout(&self.own_output[0]);
                let _ = rustix::stdio::dup2_stderr(&self.own_output[1]);
                let _ = rustix::stdio::dup2_stdin(null);
                finished.store(true, Ordering::SeqCst);
                // Wakes the thread above, which the scope waits for.
                let _ = stream.shutdown(std::net::Shutdown::Read);
                Ok((code, whole))
            });
            // Whoever reads the client's pipe waits for its last writer.
            drop(streams);
            self.take_back_surroundings();
            {
                let mut status = lock(&self.status);
                status.converting = false;
                status.conversions += 1;
                status.last_used = Instant::now();
            }
            let (code, whole) = ended.unwrap_or((1, false));
            if whole {
                // Before the client hears that it is over: its next run may
                // be here a moment later, and must not find the server busy.
                drop(turn);
            }
            let told = write_message(stream, &json!({"exit": code}));
            if !whole {
                self.say("a run ended in a panic");
                self.start_over();
            }
            docling::memory::release_free_memory();
            told
        }

        fn take_back_surroundings(&self) {
            rustix::process::umask(self.umask);
            let _ = std::env::set_current_dir(&self.dir);
        }

        /// Replace this process with a new server: the one way to end a
        /// conversion nobody waits for, and to be sure a broken one left
        /// nothing behind. The lock and the socket go with the old process;
        /// until the new one listens, runs convert by themselves.
        fn start_over(&self) -> ! {
            let _ = rustix::stdio::dup2_stdout(&self.own_output[0]);
            let _ = rustix::stdio::dup2_stderr(&self.own_output[1]);
            if self.stopping.load(Ordering::Relaxed) {
                self.exit(0);
            }
            self.take_back_surroundings();
            self.say("starting over");
            let mut command = Command::new(&self.exe);
            command.args(std::env::args_os().skip(1));
            if !self.setup["variables"]
                .as_object()
                .is_some_and(|v| v.contains_key("DOCLING_RS_NO_ARENA"))
            {
                command.env_remove("DOCLING_RS_NO_ARENA");
            }
            let failed = command.stdin(Stdio::null()).exec();
            self.say(&format!("error: {}: {failed}", self.exe.display()));
            self.exit(1)
        }
    }

    /// An unnamed file for what the loaders print.
    fn unnamed_file() -> Option<std::fs::File> {
        let path = runtime_dir().join("loading");
        let file = std::fs::File::options()
            .create(true)
            .truncate(true)
            .read(true)
            .write(true)
            .open(&path)
            .ok()?;
        let _ = std::fs::remove_file(path);
        Some(file)
    }

    /// The number in an [`ExitCode`], which only compares.
    fn exit_status(code: ExitCode) -> u8 {
        (0..=u8::MAX)
            .find(|n| ExitCode::from(*n) == code)
            .unwrap_or(1)
    }

    /// The process's resident memory, where the system says (Linux).
    fn resident_bytes() -> Option<u64> {
        let statm = std::fs::read_to_string("/proc/self/statm").ok()?;
        let pages: u64 = statm.split_whitespace().nth(1)?.parse().ok()?;
        Some(pages * rustix::param::page_size() as u64)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// Each thing that changes the output refuses the run, and says which
        /// it is without the value.
        #[test]
        fn a_mismatch_names_what_differs() {
            let ours = json!({
                "version": "1.0.0", "build": "1 2.3",
                "variables": {"DOCLING_RS_FP32": "1"},
                "tools": {"tesseract": null},
                "models": {"layout": ["/m/layout.onnx", 5, "1.0"]},
            });
            assert_eq!(mismatch(&ours, &ours), None);
            for (part, value, says) in [
                ("build", json!("1 2.4"), "another build"),
                ("variables", json!({}), "another DOCLING_RS_FP32"),
                (
                    "variables",
                    json!({"DOCLING_RS_FP32": "1", "HTTPS_PROXY": "u:secret@p"}),
                    "another HTTPS_PROXY",
                ),
                ("tools", json!({"tesseract": "/t"}), "another tesseract"),
                (
                    "models",
                    json!({"layout": ["/m/layout.onnx", 5, "2.0"]}),
                    "(layout)",
                ),
            ] {
                let mut theirs = ours.clone();
                theirs[part] = value;
                let why = mismatch(&ours, &theirs).expect(part);
                assert!(why.contains(says) && !why.contains("secret"), "{why}");
            }
        }

        #[test]
        fn relevant_variables() {
            for name in ["DOCLING_RS_FP32", "ORT_DYLIB_PATH", "https_proxy", "HOME"] {
                assert!(is_relevant(name), "{name}");
            }
            for name in ["DOCLING_RS_SERVER", "PWD", "TERM", "PATH"] {
                assert!(!is_relevant(name), "{name}");
            }
        }

        #[test]
        fn exit_codes_survive_the_wire() {
            for n in [0, 1, 2, 101, 255] {
                assert_eq!(exit_status(ExitCode::from(n)), n);
            }
        }

        #[test]
        fn durations() {
            assert_eq!(
                [5, 65, 7260].map(duration),
                ["5s", "1m 5s", "2h 1m"].map(String::from)
            );
        }
    }
}
