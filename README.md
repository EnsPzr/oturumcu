<p align="center">
  <img src="assets/icon-256.png" width="128" height="128" alt="oturumcu">
</p>

<h1 align="center">oturumcu</h1>

<p align="center">
  <b>Browse your Claude Code sessions, read every conversation, jump back in.</b><br>
  A fast terminal UI for macOS, Linux and Windows.
</p>

<p align="center">
  <a href="https://github.com/EnsPzr/oturumcu/actions/workflows/ci.yml"><img src="https://github.com/EnsPzr/oturumcu/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/EnsPzr/oturumcu/releases/latest"><img src="https://img.shields.io/github/v/release/EnsPzr/oturumcu" alt="Release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT"></a>
</p>

<p align="center"><b>English</b> · <a href="docs/i18n/README.tr.md">Türkçe</a></p>

> *Oturum* means “session” in Turkish; *oturumcu* is “the session keeper”.

## Why

Claude Code keeps every conversation on disk, but `claude --resume` only shows the
sessions of the folder you are in, and only a one-line summary of each. When you
work across many projects you lose track of *where* something was discussed and
*what* exactly was said.

`oturumcu` lists **all** your sessions from every project in one place, shows the
**full conversation** next to the list, and with one key takes you back into the
session **in its own folder**.

```text
╭ oturumcu 53 sessions ───────────────────╮╭ Add dark mode to the dashboard 1.2 MB ─────────────────────╮
│▌ Add dark mode to the dashboard         █│  folder   ~/dev/acme-dashboard                             █
│  ~/dev/acme-dashboard · 12 min ago      █│  session  4f1c2a9e-7b8d-4c1e-9a55-0d3e6b2f8c11             █
│  Fix flaky login test                   █│                                                            █
│  ~/dev/shop-api · 2 h ago               ║│▍You  2026-12-14 21:02                                      ║
│  Migrate CI to GitHub Actions           ║│  Can you add a dark mode toggle to the settings page?      ║
│  ~/dev/shop-api · yesterday             ║│                                                            ║
│  Write release notes for v2.3           ║│▍Claude  2026-12-14 21:02                                   ║
│  ~/dev/docs · 3 days ago                ║│  Sure. I'll start by looking at how themes are defined.    ║
│  Rust CLI argument parsing              ║│  ⚙ Grep  theme|colors                                      ║
│  ~/dev/tools/rcli · 2026-11-02          ║│  ⚙ Read  src/styles/theme.ts                               ║
╰─────────────────────────────────────────╯╰────────────────────────────────────────────────────────────╯
 ↑↓ select  Tab panel  PgUp/PgDn scroll  g/G top/end  / search  t show tools  Enter open session  q quit
```

## Features

- **Every session, one list** — all projects, newest first, with title, folder and
  how long ago it was used. Titles come from Claude Code's own session titles (or
  your `/rename`), falling back to your first message.
- **Read the whole conversation** — your messages and Claude's answers, with
  timestamps and simple formatting for code blocks and headings. Scroll with the
  keyboard or the mouse wheel; both panels show a scroll bar.
- **Tool calls on demand** — each tool call is one quiet line (`⚙ Bash  npm test`).
  Press `t` to also see tool output (first lines of each result, errors in red).
- **Search** — `/` filters by title, folder, first message or session id as you type.
- **Resume where it happened** — `Enter` changes to the session's folder and runs
  `claude --resume <id>`.
- **Fast with big histories** — the list reads only the start and end of each
  session file; a conversation is loaded in the background when you select it.
  A 180 MB session opens in about 0.15 s.
- **Speaks your language** — the interface follows your system language. 16
  languages are built in.
- **Read-only and offline** — it never changes your session files and never
  touches the network.

## Install

### macOS and Linux

```sh
curl -fsSL https://raw.githubusercontent.com/EnsPzr/oturumcu/main/install.sh | sh
```

The script picks the right build for your system (Intel or Apple Silicon, x86_64 or
ARM64 Linux), verifies its SHA-256 checksum and puts `oturumcu` in `~/.local/bin`.

| Variable | Meaning | Default |
|---|---|---|
| `OTURUMCU_INSTALL_DIR` | where to put the binary | `~/.local/bin` |
| `OTURUMCU_VERSION` | release tag to install, e.g. `v0.1.0` | latest |

```sh
curl -fsSL https://raw.githubusercontent.com/EnsPzr/oturumcu/main/install.sh | OTURUMCU_INSTALL_DIR=/usr/local/bin sh
```

### Windows (PowerShell)

```powershell
irm https://raw.githubusercontent.com/EnsPzr/oturumcu/main/install.ps1 | iex
```

It installs `oturumcu.exe` into `%LOCALAPPDATA%\Programs\oturumcu` and adds that
folder to your user `PATH`. Open a new terminal afterwards. The same
`OTURUMCU_INSTALL_DIR` and `OTURUMCU_VERSION` variables work here too.

Windows Terminal is recommended; the classic console works but draws borders and
colors less nicely.

### With Cargo

If you have Rust installed:

```sh
cargo install --git https://github.com/EnsPzr/oturumcu
```

### Manual download

Every [release](https://github.com/EnsPzr/oturumcu/releases/latest) has ready-made
builds. Download the one for your system, unpack it and put `oturumcu`
(`oturumcu.exe` on Windows) somewhere on your `PATH`.

| System | File |
|---|---|
| macOS, Apple Silicon | `oturumcu-aarch64-apple-darwin.tar.gz` |
| macOS, Intel | `oturumcu-x86_64-apple-darwin.tar.gz` |
| Linux, x86_64 | `oturumcu-x86_64-unknown-linux-musl.tar.gz` |
| Linux, ARM64 | `oturumcu-aarch64-unknown-linux-musl.tar.gz` |
| Windows, x64 | `oturumcu-x86_64-pc-windows-msvc.zip` |
| Windows, ARM64 | `oturumcu-aarch64-pc-windows-msvc.zip` |

Each file has a `.sha256` next to it.

### From source

```sh
git clone https://github.com/EnsPzr/oturumcu
cd oturumcu
cargo install --path .
```

## Usage

```sh
oturumcu              # open the browser
oturumcu --list       # print the list and exit (id, folder, title)
oturumcu --all        # also show claude-mem observer and temp-folder sessions
oturumcu --lang de    # use another interface language
```

| Option | Meaning |
|---|---|
| `-a`, `--all` | include sessions that are usually noise: claude-mem observer sessions and sessions started in temporary folders |
| `-l`, `--list` | print `id  folder  title` for every session, without the UI; handy with `grep` |
| `--lang <code>` | interface language, e.g. `en`, `tr`, `de` (see below) |
| `-V`, `--version` | print the version |
| `-h`, `--help` | print help |

### Keys

| Key | Action |
|---|---|
| `↑` `↓` / `j` `k` | move in the list (or scroll the conversation when it has focus) |
| `Tab`, `←` `→`, `h` `l` | switch between the list and the conversation |
| `PgUp` `PgDn`, `Space`, `b` | scroll the conversation one page |
| `Ctrl+D` `Ctrl+U` | scroll half a page |
| `J` `K` | scroll the conversation one line, from either panel |
| `g` / `G`, `Home` / `End` | jump to the top / bottom |
| mouse wheel | scrolls the panel under the pointer |
| click | select a session / focus a panel |
| `/` | search; type to filter, `Enter` to keep the filter, `Esc` to clear it |
| `t` | show or hide tool output |
| `Enter` | open the selected session |
| `q`, `Esc`, `Ctrl+C` | quit |

### Opening a session

`Enter` closes the browser, changes to the folder the session was started in and
runs:

```sh
claude --resume <session-id>
```

- On macOS and Linux `oturumcu` *becomes* `claude` (it uses `exec`), so nothing is
  left running behind it.
- On Windows it starts `claude` as a child process and exits with the same code when
  you leave Claude. Both `claude.exe` (native installer) and `claude.cmd` (npm) are
  found.
- Your shell stays in the folder it was in before; only Claude runs in the session's
  folder.
- If that folder no longer exists, you get a message instead.

## Languages

The interface language is chosen in this order:

1. `--lang <code>`
2. the `OTURUMCU_LANG` environment variable
3. your system language
4. `LC_ALL`, `LC_MESSAGES`, `LANG`
5. English

Available: `en` English, `tr` Türkçe, `de` Deutsch, `fr` Français, `es` Español,
`it` Italiano, `pt` Português, `nl` Nederlands, `pl` Polski, `ru` Русский,
`uk` Українська, `zh` 简体中文, `ja` 日本語, `ko` 한국어, `ar` العربية,
`id` Bahasa Indonesia.

The conversation itself is shown as it was written.

## How it works

Claude Code stores each session as a JSON Lines file:

| System | Location |
|---|---|
| macOS, Linux | `~/.claude/projects/<project>/<session-id>.jsonl` |
| Windows | `%USERPROFILE%\.claude\projects\<project>\<session-id>.jsonl` |

If you set `CLAUDE_CONFIG_DIR`, `oturumcu` reads `$CLAUDE_CONFIG_DIR/projects`
instead.

- **The list** reads the first 512 KB of each file (folder and first message) and
  the last 1 MB (session titles), all files in parallel. Empty sessions are skipped.
- **The conversation** shows your messages, Claude's text answers, slash commands
  and tool calls. Hidden: Claude's thinking, `<system-reminder>` blocks, sub-agent
  side chains and internal meta messages.
- **Nothing is written.** `oturumcu` only reads these files.

## Troubleshooting

**“No sessions found”** — Claude Code has not saved any session yet, or it uses a
different config folder. Check `ls ~/.claude/projects` or set `CLAUDE_CONFIG_DIR`.

**A session I expect is missing** — sessions without any message are skipped, and
claude-mem / temp-folder sessions are hidden unless you pass `--all`.

**`Could not start claude`** — `claude` is not on your `PATH`. Check with
`claude --version` (on Windows: `where claude`).

**Boxes or odd characters on Windows** — use Windows Terminal and a font with
box-drawing characters, such as Cascadia Mono.

**Mouse wheel scrolls the terminal instead** — some terminals need mouse reporting
turned on; the keyboard always works.

## Uninstall

- macOS / Linux: `rm ~/.local/bin/oturumcu` (or wherever you installed it)
- Windows: delete `%LOCALAPPDATA%\Programs\oturumcu` and remove it from your user `PATH`
- Cargo: `cargo uninstall oturumcu`

## Development

```sh
cargo run                 # open the UI
cargo run -- --list       # quick check of the scanner
cargo test
cargo clippy --all-targets -- -D warnings
```

Code layout: `src/scan.rs` builds the session list, `src/convo.rs` reads and renders
a conversation, `src/ui.rs` is the terminal UI, `src/i18n.rs` holds the translations.

Releases are built by GitHub Actions for six targets when a `v*` tag is pushed.

## License

[MIT](LICENSE)
