<p align="center">
  <img src="assets/idetea.svg" width="112" alt="IDE TEA icon: a glass of iced tea">
</p>

<h1 align="center">IDE TEA</h1>

<p align="center"><b>Just code. Add ice.</b></p>

<p align="center">
  A fast, quiet IDE in pure Rust, where coding agents ask before they act.<br>
  Free, always: <a href="LICENSE">Apache 2.0</a>. No account, no telemetry, no marketplace.
</p>

<p align="center">
  <a href="https://github.com/fabiocmazzo/idetea/actions/workflows/ci.yml"><img src="https://github.com/fabiocmazzo/idetea/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
  <a href="https://github.com/fabiocmazzo/idetea/releases"><img src="https://img.shields.io/github/v/release/fabiocmazzo/idetea?include_prereleases&amp;label=release" alt="Release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache%202.0-blue" alt="License: Apache 2.0"></a>
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-2024-orange?logo=rust" alt="Rust 2024"></a>
  <a href="https://github.com/iced-rs/iced"><img src="https://img.shields.io/badge/GUI-iced%200.14-3645ff" alt="GUI: iced 0.14"></a>
  <img src="https://img.shields.io/badge/platform-Linux%20%7C%20macOS%20%7C%20Windows-lightgrey" alt="Platforms: Linux, macOS, Windows">
  <a href="https://codeberg.org/fabiocmazzo/idetea"><img src="https://img.shields.io/badge/Codeberg-mirror-2185D0?logo=codeberg&amp;logoColor=white" alt="Codeberg mirror"></a>
</p>

<p align="center">
  <a href="https://apps.microsoft.com/detail/9nt6zpn5mhdh"><img src="assets/ms-store/en.svg" alt="Download from the Microsoft Store" height="44"></a>
</p>

<p align="center">
  <b>English</b> · <a href="README.pt-BR.md">Português</a> · <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> ·
  <a href="README.ja.md">日本語</a> · <a href="README.zh-CN.md">中文（简体）</a><br>
  <a href="https://idetea.belabs.cloud/"><b>Website and guides</b></a>
  · <a href="https://github.com/fabiocmazzo/idetea">GitHub</a>
  · <a href="https://codeberg.org/fabiocmazzo/idetea">Codeberg</a> (mirror)
</p>

<p align="center">
  <a href="https://idetea.belabs.cloud/#demo">
    <img src="assets/demo-preview.gif" width="880" alt="Narrated demo: quick open, Rust with syntax highlighting, a split editor, the integrated terminal, then an agent form in the Interfaces panel while the Tea mascot switches to Attention.">
  </a>
</p>

<p align="center">
  <a href="https://idetea.belabs.cloud/#demo"><b>Watch the 52-second demo</b></a>
  · narrated in English, subtitles burned in<br>
  GitHub does not play a video file from the repository inside the README.
  The clip above opens it on the website, where it plays with sound.
  The file itself is <a href="assets/idetea-demo.mp4"><code>assets/idetea-demo.mp4</code></a>.
</p>

---

> **Status:** in active development, before 1.0. Built and tested on Linux, macOS (Apple Silicon) and Windows (x86_64).
> Expect rough edges, and please report them.

## Who it’s for

People who write code with an agent in the terminal next to the editor: Claude Code, Codex, or any agent that reads
`AGENTS.md` and `CLAUDE.md`. IDE TEA does not put a chat model inside the window. It gives that agent a small,
file-based way to ask you things, and it keeps you in charge of every command.

## Why people stay

**Fast.** Starts in well under 200 ms. A 50 MB file opens in a tenth of a second, and a minified file with one giant
line opens in a light mode instead of freezing the window.

**Quiet.** No account, no telemetry, no marketplace, no pop-ups you did not ask for. The network is used only when
you ask (push, pull, fetch, or a skill you install). Look, keys and panels live in one plain TOML file.

**You approve what runs.** An agent writes a small JSON file and the IDE shows a form: options, checkboxes, text,
images, sounds, step-by-step manual tests. A terminal request shows the whole command first. A helper can run in its
own git worktree. A project can never grant itself permission. Your allow list lives in *your* config.

**Complete where it counts.** Multi-cursor, temporary zoom, an optional vim mode, file tree, project search,
integrated terminal, git (stage, diff, commit, push and pull), LSP, debugging with gdb, and previews for Markdown,
SVG, images and PDF.

**Small inside.** The core only edits files. The tree, the terminal, git and the debugger are extensions you can
turn off. Tea, a pixel-art teacup, watches for a waiting question (one click opens the right panel) and collapses
into the status bar when you want the corner back.

One command teaches the project's agents: "Interfaces: teach this project's agents" writes the protocol into
`AGENTS.md` and `CLAUDE.md`.

## Features in action

Five short clips, narrated in English, with subtitles burned in. GitHub does not play a video file from the
repository inside the README. The posters open the clip on the website, where it plays with sound. The files
themselves are in `assets/`.

<table>
<tr>
  <td width="50%" valign="top">
    <a href="https://idetea.belabs.cloud/#feature-agents"><img src="assets/agents-poster.png" width="440" alt="Agents: Agents in your terminal. Memory in your repo."></a><br>
    <a href="https://idetea.belabs.cloud/#feature-agents"><b>Agents</b></a> · 57 seconds<br>
    Agents in your terminal. Memory in your repo.<br>
    <a href="assets/idetea-agents.mp4"><code>assets/idetea-agents.mp4</code></a>
  </td>
  <td width="50%" valign="top">
    <a href="https://idetea.belabs.cloud/#feature-tables"><img src="assets/tables-poster.png" width="440" alt="Tables: Your data as a table. Still just text."></a><br>
    <a href="https://idetea.belabs.cloud/#feature-tables"><b>Tables</b></a> · 45 seconds<br>
    Your data as a table. Still just text.<br>
    <a href="assets/idetea-tables.mp4"><code>assets/idetea-tables.mp4</code></a>
  </td>
</tr>
<tr>
  <td width="50%" valign="top">
    <a href="https://idetea.belabs.cloud/#feature-lsp"><img src="assets/lsp-poster.png" width="440" alt="LSP: Deep language support, built in."></a><br>
    <a href="https://idetea.belabs.cloud/#feature-lsp"><b>LSP</b></a> · 41 seconds<br>
    Deep language support, built in.<br>
    <a href="assets/idetea-lsp.mp4"><code>assets/idetea-lsp.mp4</code></a>
  </td>
  <td width="50%" valign="top">
    <a href="https://idetea.belabs.cloud/#feature-encodings"><img src="assets/encodings-poster.png" width="440" alt="Encodings: Old files, new editor, nothing lost."></a><br>
    <a href="https://idetea.belabs.cloud/#feature-encodings"><b>Encodings</b></a> · 47 seconds<br>
    Old files, new editor, nothing lost.<br>
    <a href="assets/idetea-encodings.mp4"><code>assets/idetea-encodings.mp4</code></a>
  </td>
</tr>
<tr>
  <td width="50%" valign="top">
    <a href="https://idetea.belabs.cloud/#feature-mascot"><img src="assets/mascot-poster.png" width="440" alt="Mascot: A calm cup of tea, in your language."></a><br>
    <a href="https://idetea.belabs.cloud/#feature-mascot"><b>Mascot</b></a> · 52 seconds<br>
    A calm cup of tea, in your language.<br>
    <a href="assets/idetea-mascot.mp4"><code>assets/idetea-mascot.mp4</code></a>
  </td>
  <td width="50%" valign="top"></td>
</tr>
</table>

## Install

**Linux, macOS and Windows, ready to run.** The current release is
[v0.29.0](https://github.com/fabiocmazzo/idetea/releases/tag/v0.29.0).
`SHA256SUMS` on that page has the checksums. Change `VERSION` when a newer one is out, or pick the file from
[Releases](https://github.com/fabiocmazzo/idetea/releases).

**Linux (x86_64).** Unpack and run `install.sh`. It puts `idetea` in `~/.local/bin` and adds it to the app menu:

```sh
VERSION=0.29.0
curl -fsSL -O "https://github.com/fabiocmazzo/idetea/releases/download/v${VERSION}/idetea-${VERSION}-x86_64-linux.tar.gz"
tar -xzf idetea-${VERSION}-x86_64-linux.tar.gz
cd idetea-${VERSION}-x86_64-linux
./install.sh
```

For ARM, use `idetea-${VERSION}-aarch64-linux.tar.gz` instead. If you prefer a single file, download
`IDE_TEA-${VERSION}-x86_64.AppImage` (or `IDE_TEA-${VERSION}-aarch64.AppImage`), then `chmod +x` and run it.
`--install-desktop` adds it to the menu.

**macOS (Apple Silicon).** The archive contains `IDE TEA.app`:

```sh
VERSION=0.29.0
curl -fsSL -O "https://github.com/fabiocmazzo/idetea/releases/download/v${VERSION}/idetea-${VERSION}-aarch64-macos.tar.gz"
tar -xzf idetea-${VERSION}-aarch64-macos.tar.gz
cd idetea-${VERSION}-aarch64-macos
./idetea --install-desktop   # creates ~/Applications/IDE TEA.app
```

There is no Intel Mac build yet.

**Windows (x86_64).**

<a href="https://apps.microsoft.com/detail/9nt6zpn5mhdh"><img src="assets/ms-store/en.svg" alt="Download from the Microsoft Store" height="44"></a>

The simplest way is the [Microsoft Store](https://apps.microsoft.com/detail/9nt6zpn5mhdh), signed and with automatic updates. Without the Store:
Download and run
[IDE_TEA-0.29.0-x86_64-setup.exe](https://github.com/fabiocmazzo/idetea/releases/download/v0.29.0/IDE_TEA-0.29.0-x86_64-setup.exe),
or unpack the portable
[idetea-0.29.0-x86_64-windows.zip](https://github.com/fabiocmazzo/idetea/releases/download/v0.29.0/idetea-0.29.0-x86_64-windows.zip)
(`idetea.exe` is inside). In PowerShell:

```powershell
$Version = "0.29.0"
Invoke-WebRequest -Uri "https://github.com/fabiocmazzo/idetea/releases/download/v$Version/IDE_TEA-$Version-x86_64-setup.exe" -OutFile "IDE_TEA-$Version-x86_64-setup.exe"
Start-Process ".\IDE_TEA-$Version-x86_64-setup.exe"
```

**From source.** You need [Rust](https://rustup.rs) (stable). The package is `tea-app`; the binary is named `idetea`:

```sh
cargo install --locked --git https://github.com/fabiocmazzo/idetea tea-app
idetea --install-desktop   # optional: app menu entry and icon
```

Optional: `git` for the git integration, `gdb` 14+ (or `lldb-dap` on macOS) for debugging, and the language servers
you use (rust-analyzer, clangd, pyright, typescript-language-server, gopls, lua-language-server, zls, `zx lsp`, `hare-lsp` for Hare and `moon lsp` for MoonBit are already set up).

## Code signing and privacy

The Windows installer is not code-signed yet, so SmartScreen may warn the first time it runs. This program will not
transfer any information to other networked systems unless specifically requested by the user. See
[`CODE_SIGNING_POLICY.md`](CODE_SIGNING_POLICY.md).
The Microsoft Store version is signed and does not show this warning.

## Quick start

```sh
idetea                # open the current folder as a project
idetea src/main.rs    # current folder + this file
idetea ~/project      # another folder
idetea new my-app --model rust --agent claude     # a new project, with an agent ready to start it
```

Inside the IDE: `Ctrl+Shift+P` opens the command palette, `Ctrl+P` opens a file by name, `F1` shows every shortcut.
The guides are on the [website](https://idetea.belabs.cloud/).

## Why IDE TEA, and when not

[`docs/comparativo-ides.en.md`](docs/comparativo-ides.en.md) is an honest comparison with VS Code, Cursor, Zed, JetBrains
and Helix, updated for 0.15.0. In short:

- Terminal agents get a native, file-based protocol (forms, approved commands, worktrees, the Tea mascot). That is
  the thing the other editors in that note do not have.
- There is no ghost-text autocomplete, on purpose. If you want Tab-to-complete or inline diffs, that document points
  at Cursor, Windsurf or Zed.
- Debugger coverage is behind VS Code and JetBrains (gdb and lldb-dap only).

### Tea

The teacup in the corner has several lines for each mood. It notices a save, a long pause, the time of day, and
the debugger's build, and it can mention a real shortcut now and then. `[mascot] chatty` is `quiet`, `normal` or
`chatty`; `[mascot] tips` turns the hints on or off. The whole interface, including Tea, is in Portuguese, English,
Spanish, French, German, Italian, Japanese and Simplified Chinese (`[ui] language`, or the system language). It
also speaks once about a disk conflict with unsaved edits, a git conflict, a finished task or debug session, a
character the encoding can't hold, and a replace-all. Warnings and cleared errors stay in chatty mode. The same
switches are in Settings. `idetea mascot setup-hooks` adds Claude Code hooks and leaves the ones already in the
file. It does not take focus.

## Star the repository

If this is the editor you wanted, [star IDE TEA](https://github.com/fabiocmazzo/idetea). It is one person's project,
and a star is how the next person finds it.

## About the name

It started as a joke. The IDE is built with **iced**, so of course it had to be **Iced Tea**.

Then the other meaning showed up. In Portuguese, **TEA** stands for *Transtorno do Espectro Autista*: autism
spectrum disorder. The author is autistic, and the double meaning felt right, so it stuck. Maybe it also explains
a few things about the IDE: it likes predictability, plain text you can read, and as little noise as possible.

Read more in the [manifesto](MANIFESTO.md).

## Documentation

- [Manifesto](MANIFESTO.md): what IDE TEA believes in, and what it will not do.
- [Website](https://idetea.belabs.cloud/): the demo, install, and the guides.
- [Contributing](CONTRIBUTING.md): how to build, test and open a pull request.
- [Features and shortcuts](docs/features.md): the full list.
- [Languages](docs/languages.md): what the IDE does for each language, including Hare and MoonBit, with
  [examples](examples/languages) to try.
- [Interfaces for agents](docs/interfaces/formato.md) and [agent terminals](docs/terminais-de-agente.md) (in
  Portuguese for now).
- [SPEC.md](SPEC.md) (in Portuguese for now) and [DEVELOPMENT.md](DEVELOPMENT.md): specification, architecture and how to build,
  test and write an extension (the guide also exists in Portuguese: [DESENVOLVIMENTO.md](DESENVOLVIMENTO.md)).

## License

IDE TEA is free software under the [Apache License 2.0](LICENSE): use it, study it, change it and share it,
commercially too. It is free of charge and it will stay that way.

The interface icons come from [Codicons](https://github.com/microsoft/vscode-codicons) © Microsoft, under
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) (see
[`crates/tea-core/assets/NOTICE.md`](crates/tea-core/assets/NOTICE.md)).
