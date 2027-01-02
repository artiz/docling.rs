# docling-rs

The command-line interface of [docling.rs](https://github.com/docling-project/docling.rs)
— a Rust port of IBM's [docling](https://github.com/docling-project/docling).
One static binary converts PDF, Office, HTML, scans, audio and 40-odd other
formats to Markdown, docling JSON, HTML, text, DocLang, LaTeX, Pandoc AST,
WebVTT or RAG chunks; `docling-rs serve` is the HTTP API and
`docling-rs mcp` a Model Context Protocol server for AI agents.

```bash
curl -fsSL https://raw.githubusercontent.com/docling-project/docling.rs/master/scripts/install/install.sh | bash
# or: cargo install --locked docling-cli   (models: scripts/install/download_dependencies.sh)
```

Install from crates.io with `--locked`: it builds with the dependency versions
the release was tested with. Older releases required their sibling crates
with a caret, so without it they can pick up a newer, incompatible
`docling-core` and fail to compile.

## Usage

```bash
docling-rs report.pdf > report.md                # Markdown, streamed page by page (--no-stream to buffer)
docling-rs --strict report.docx                  # the cleaner Markdown dialect
docling-rs report.pdf --to json                  # docling JSON; also html, text, dclx, latex, pandoc, typst, vtt, chunks, images
docling-rs --images referenced report.pdf > out.md   # pictures to ./artifacts/*.png (embedded = data: URIs)
docling-rs recording.mp3                         # Whisper transcript; --asr-model whisper_tiny_en for a preset
cat report.docx | docling-rs --from docx -       # stdin (#668)
docling-rs https://example.com/whitepaper.pdf    # a URL; --mime-type when it has no extension
docling-rs "data:text/html;base64,PGgxPkhpPC9oMT4="
docling-rs --progress report.pdf > report.md     # progress bars on stderr (#783; the default when stderr is a terminal and the document is not printed to it, --no-progress hides them)
docling-rs --fail-on-empty-pages scan.pdf > s.md  # exit 1 when a page produced no text (#1405; without it, a stderr warning per such page)
docling-rs --help                                # every flag; --version lists the compiled-in features
docling-rs --list-input-formats                  # what this build converts, one per line
docling-rs doctor                                # which models are installed, where they are looked for, what works
docling-rs server start                          # keep the models loaded: later runs skip the load
```

Every option — OCR engine and language, page ranges, image handling,
enrichment, PII redaction, the VLM pipeline — is in
[`docs/OPTIONS.md`](../../docs/OPTIONS.md); the library guide
([`crates/docling`](../docling/README.md)) explains what each does.

## Is everything installed? — `docling-rs doctor`

`docling-rs report.pdf` stops with "model not found" when the ONNX models are
not where it looks. `docling-rs doctor` (#1692) shows the whole picture and
converts nothing:

- the build: version, cargo features, ONNX Runtime and the execution provider;
- every model — layout, TableFormer and OCR, which PDFs and images require,
  and the optional ones (picture classifier, CodeFormula, NER, the chunk
  tokenizer, each speech model) — with the path it resolves to;
- the directories searched, in order: `.models/` in the working directory,
  `$DOCLING_RS_MODELS_DIR`, `.models/` beside the executable and one level
  above it — and the Python and MCP packages' cache
  (`~/.cache/docling.rs/models`), which the command does not search by itself:
  when it has what is missing, the report gives the `export` that uses it;
- `ffmpeg` and `tesseract`, and the variables that are set;
- what works now, and one command for each thing that is missing.

```bash
docling-rs doctor                                # exit 1 when a required model is missing
docling-rs doctor --json | jq -r '.models[] | select(.found | not) | .name'
```

It asks the same functions the pipeline picks its files with, so a path it
reports is the one a conversion opens. It checks that a file is there and not
empty, not that the model loads.

## Models loaded between runs — `docling-rs server`

Every `docling-rs report.pdf` loads the layout, table and OCR models before it
reads the first page. `docling-rs server start` leaves them loaded in a
background process, and every later run of the command that needs them is done
there — nothing else about the run changes:

```bash
docling-rs server start          # waits until the models are loaded; --idle-timeout SECS (1 hour; 0 = never), --lazy, --foreground
docling-rs report.pdf > report.md
docling-rs server show           # state, conversions, memory, whether runs from here use it (exit 1: not running); --json
docling-rs server stop           # once a conversion in progress is done
```

`--server` — or `DOCLING_RS_SERVER` for every run — says whether a run may use
it:

| Value | |
|---|---|
| `auto` (default) | a running server; without one, the run converts by itself |
| `start` | start one first when none runs |
| `only` | the server or an error |
| `off` | never |

What it saves is the load, not the conversion, so it shows on short documents.
Medians of five runs, 4 vCPU, INT8 layout, no GPU:

| | by itself | on the server |
|---|---:|---:|
| one page with a table (`2305.03393v1-pg9.pdf`) | 1.08 s | 0.88 s |
| the same, `--no-table-former` | 0.46 s | 0.27 s |
| a scanned page (`ocr_test.pdf`) | 1.06 s | 0.84 s |
| four pages (`normal_4pages.pdf`) | 1.57 s | 1.33 s |
| nine pages (`2206.01062.pdf`) | 5.8 s | 6.0 s |

For many documents at once `--output DIR` is the better tool: one process, one
load.

- **The output is the same**, to the byte and to the exit code: the command
  hands the server its arguments, its directory and its stdin, stdout and
  stderr, and the server runs the code the command would have run. Relative
  paths, pipes, the progress bar and the umask are the caller's.
- **Only a run with the same setup**: the same `docling-rs` binary, the same
  `DOCLING_*`, `ORT_*`, `CUDA_*` and proxy variables, the same model files as
  seen from the working directory. Otherwise the run converts by itself and a
  note on stderr says what differs; `server start` again replaces the server.
- **One run at a time.** A run that finds it busy converts by itself.
- **What is warm is the PDF and image pipeline**, with the model switches of
  the last run: one with others (`--no-table-former`, `--enrich-formula`, …)
  loads its models once and leaves those. Speech models are loaded per run, so
  audio and video do not use the server; nor do office documents, web pages,
  `--text-layer-only` and `--pipeline vlm`, which load no model.
- Ctrl-C ends the run as always; the server drops it by starting over, and is
  back in about a second.
- It takes 0.4–0.6 GB while it waits (as `serve`, it runs without ONNX
  Runtime's arena; `DOCLING_RS_NO_ARENA=0` at `start` *and* for the runs keeps
  it: 0.1 s faster a run, up to 2 GB).
- The socket and the log are in `$XDG_RUNTIME_DIR/docling-rs/`, else
  `/tmp/docling-rs-<uid>/`, a directory only you can enter.

Linux and macOS. On Windows, and for other programs and machines, the HTTP API
([`docling-rs serve`](#http-server)) keeps the models loaded.

## Shell completions

`docling-rs completions bash|zsh|fish|powershell` prints a completion script:
every flag `--help` lists, the values it names (`--to`, `--images`,
`--ocr-engine`, …), the input formats for `--from`, the speech models for
`--asr-model`, the subcommands, and files for the rest.

```bash
echo 'source <(docling-rs completions bash)' >> ~/.bashrc
echo 'source <(docling-rs completions zsh)' >> ~/.zshrc        # after compinit
docling-rs completions fish > ~/.config/fish/completions/docling-rs.fish
```

PowerShell, in `$PROFILE`:

```powershell
docling-rs completions powershell | Out-String | Invoke-Expression
```

## Batch conversion — several sources, `--input` / `--output`

One warm process converts many documents (#205, #489): any number of
positional sources — files, directories, quoted globs, ZIP archives — or
`--input GLOB|DIR`, into `--output DIR`. The ML models load once; a failing
file is reported and skipped (non-zero exit at the end, `--abort-on-error`
to stop at the first); output paths print to stdout, progress to stderr.

```bash
docling-rs a.docx sub/b.docx other/c.pdf --output ./converted   # a.md, b.md, c.md
docling-rs --to md,json report.pdf --output ./converted          # report.md + report.json
docling-rs --input '/data/reports/**/*.pdf' --output ./out --to json   # tree kept: out/2024/q1/a.json
docling-rs --input /data/reports --output ./out                  # recursive sweep, convertible files only
docling-rs bundle.zip --output out/                              # every document inside: out/bundle/<entry>.md (#557)
docling-rs bundle.zip > bundle.md                                # one document: `## <entry path>` + each entry (#677)
docling-rs bundle.zip --archive-merge --output out/              # the same, as out/bundle.md
```

| Flag | Meaning |
|---|---|
| `--to FMT[,FMT]` (repeatable) | every format for each document; several need `--output` |
| `--output DIR` · `--output-file PATH` | the output directory · one input, one format, exactly that path (#611) |
| `--output-dirs auto\|flat\|mirror` | layout under `--output` (#496): mirror a directory's / glob's tree, land plain files by stem (default); everything flat as `<stem>.<ext>`; everything by its path relative to the CWD |
| `--images referenced` | each document's pictures in a sibling `<stem>_artifacts/` |
| `--jobs N` | declarative formats in parallel (PDFs share the one warm pipeline) |
| `--abort-on-error` | stop at the first failed file (Python's flag) |
| `--list-input-formats` · `--list-output-formats` | what this build converts, one per line (#603) — ask the binary instead of hard-coding a list |
| `-` · `http(s)://…` · `data:…` · `file:…` | stdin, a fetched URL, an inline document, a path through the URL grammar — as sources anywhere a path goes (#668); `--from FORMAT` / `--mime-type TYPE` type what carries no extension, `--no-url-fetch` refuses URLs |

Every other flag (`--strict`, `--pages`, `--ocr-lang`, `--pipeline vlm`,
enrichment, …) applies to the whole batch. Collision rules, the ZIP limits
and outcomes, email attachments (`EmailAttachments`, Python
`email_attachments()`, Node `emailAttachments()`, #561) and the progress /
exit-code details: [`docs/OPTIONS.md` § CLI batch
mode](../../docs/OPTIONS.md#cli-batch-mode).


## MCP server — `docling-rs mcp`

`docling-rs mcp` (#669) is a [Model Context Protocol](https://modelcontextprotocol.io)
server, so agents — Claude Desktop, Claude Code, Cursor, VS Code, any MCP
client — convert documents themselves. It is in the default build: the
release binaries, `cargo install docling-cli` and the `ghcr.io/docling-project/docling-rs`
image all carry it, and `uvx docling-rs-mcp` runs the same server from PyPI
(below). Three tools, and a fourth the operator opts into:

| Tool | What it returns |
|---|---|
| `convert_to_markdown(uri)` | Markdown of the document behind an `http:`/`https:`/`file:`/`data:` URI or a path — **MarkItDown's MCP tool, same name and contract**, so a `markitdown-mcp` setup switches by changing the command |
| `convert(uri, to?, images?, options?)` | `to` = `md` (default), `json` (docling's `DoclingDocument`), `html`, `text`, `latex`, `typst`, `chunks`, `vtt`, `pandoc`; `options` = the [shared conversion options](../../docs/OPTIONS.md) (`{"pages": "1-5"}`, `{"text_layer_only": true}`, `{"ocr_lang": "ch"}`, `{"password": "…"}`, …; a value may be text — `{"text_layer_only": "true"}`, `{"ocr_scale": "1.5"}` — as MCP Inspector's form sends it) |
| `list_input_formats()` | the extensions this server converts |
| `convert_batch(sources, output_dir, to?, images?, options?, overwrite?)` | only with `--allow-write DIR` (#1694): converts many local files — paths, directories (recursively, subfolders kept) or globs (`reports/*.pdf`, `**/*.docx`) under `--root` — into files under `output_dir` inside `DIR`, and answers with a JSON summary (each output path and size, an error per failed file) instead of the text; one failed file does not stop the batch, existing files are kept unless `overwrite: true`, at most 1000 files a call |

Claude Desktop (`claude_desktop_config.json`) or any client that launches
stdio servers:

```json
{
  "mcpServers": {
    "docling": {
      "command": "docling-rs",
      "args": ["mcp", "--root", "/Users/me/Documents"]
    }
  }
}
```

```bash
claude mcp add docling -- docling-rs mcp --root ~/Documents     # Claude Code
```

Coding agents take the server together with two skills as one plugin — install
lines for Claude Code, Codex, Copilot CLI, Gemini CLI, Cursor, Droid and
opencode: [`plugin/README.md`](../../plugin/README.md).

With only Python and [uv](https://docs.astral.sh/uv/) at hand —
MarkItDown's `uvx markitdown-mcp` route — the PyPI launcher `docling-rs-mcp`
runs the same server, compiled into the `docling-rs` wheel:

```json
{
  "mcpServers": {
    "docling": { "command": "uvx", "args": ["docling-rs-mcp", "--root", "/Users/me/Documents"] }
  }
}
```

`uvx docling-rs-mcp --download-models` fetches the layout, OCR and table
models (~720 MB) into the docling.rs cache once (`=all` adds the code/formula
enrichment models); the launcher finds them there from any directory. With
the `docling-rs` package installed the server is also
`python -m docling_rs.mcp`, and on NVIDIA GPUs
`uv run --with docling-rs-cuda python -m docling_rs.mcp`. PyPI's macOS wheel
is Apple Silicon only, so on an Intel mac uvx compiles the package on first
start (a Rust toolchain is required) — run the `--download-models` line once
before adding the server to a client. Each release published to PyPI is also published to
the official MCP registry as `io.github.docling-project/docling-rs` and gets
the MCP bundle (`docling-rs-mcp-<version>.mcpb`) attached; Glama builds the launcher
from the build spec on its admin page and reads `glama.json`; the root
`Dockerfile` is the launcher on a slim Python image
([`docs/MCP_REGISTRIES.md`](../../docs/MCP_REGISTRIES.md)).

The container image has the models baked in; mount the folder at the same
path inside so the paths the agent sees are the paths the server reads:

```json
{
  "mcpServers": {
    "docling": {
      "command": "docker",
      "args": ["run", "-i", "--rm", "-v", "/Users/me/Documents:/Users/me/Documents",
               "ghcr.io/docling-project/docling-rs", "mcp", "--root", "/Users/me/Documents"]
    }
  }
}
```

Streamable HTTP instead of stdio, for clients that connect to a URL:
`docling-rs mcp --http` serves `http://127.0.0.1:3001/mcp` (`--host`,
`--port`; `--bearer-token` or `DOCLING_RS_MCP_TOKEN` to require
`Authorization: Bearer …`).

What a tool call may reach is the operator's decision, not the model's:
local paths and `file:` URIs are confined to `--root` (repeatable; the
working directory by default — unless that is the file-system root, where
desktop clients often start servers: there `--root` is required — checked
before and after resolving symlinks);
writes only with `--allow-write DIR`, and only under `DIR` (checked before
anything is created and for every directory it creates, so a symlink cannot
lead out; never through a symlink, never over an input, an existing file
only with `overwrite`) — without the flag `convert_batch` is not listed;
`http(s)` URLs — and remote images, a request-supplied `vlm_endpoint` — only
with `--allow-url-fetch`, through the SSRF block-list on every redirect hop
with a 256 MiB / 300 s cap; `--http` refuses a non-loopback bind without
`--allow-remote`, and one without a bearer token (`--bearer-token` /
`DOCLING_RS_MCP_TOKEN`) unless `--no-auth`, and checks `Host`/`Origin` on
loopback. Details in
[docs/SECURITY.md](../../docs/SECURITY.md#docling-rs-mcp-model-context-protocol-server-669).
Markdown comes with compact tables (fewer tokens; `"compact_tables": false`
for docling's padded ones). Without the layout models (a bare release
binary — fetch them with `scripts/install/download_dependencies.sh`, or point
`DOCLING_RS_MODELS_DIR` at a `.models` directory in the client's `env`), PDFs
convert from their text layer, as MarkItDown's do, instead of failing; a scan,
which has none, is an error that says how to get the models.
The PDF/image models load on the first call that needs them and stay loaded
— one warm pipeline per server, as in `docling-serve` — so later calls skip
the load (a 5-page PDF: 5.4 s first, 2.6 s after), and memory stays flat
between calls (~0.6 GB with the models resident; ONNX Runtime's CPU arena is
off and freed buffers go back to the OS — `DOCLING_RS_NO_ARENA=0` restores
the arena). Calls carrying a progress token get a heartbeat every 10 s while
a long PDF converts. Flags take `--flag value` or `--flag=value`
(`--allow-url-fetch=false`), the form catalog configs generate.


## HTTP server

`docling-rs serve` (built with `--features serve`) runs the HTTP conversion
API, the same as the standalone `docling-serve` binary:
[`crates/docling-serve`](../docling-serve/README.md).

## License

MIT, like the rest of docling.rs.
