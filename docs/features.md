# IDE TEA: features and shortcuts

The full list, for the technical reader. For the short version, see the [README](../README.md).

> Before 1.0. Built and tested on Linux, macOS (Apple Silicon) and Windows (x86_64).

## Editor

- Open a file by name (`Ctrl+P`) with fuzzy search; `main.rs:42` jumps straight to the line.
- Go to a symbol (function, type, method…) in the file (`Ctrl+Shift+O`) or in the project (`Ctrl+T`).
- Tabs with a modified marker; open (`Ctrl+O`), save and save as, with the system file dialog.
- Syntax highlighting for about 200 languages and file types (TOML, `.env`, INI, Dockerfile, TypeScript, Zig,
  [Ziex](https://ziex.dev) `.zx`…); light and dark themes (plus iced's themes: Nord, Dracula…). More languages:
  put `.sublime-syntax` files in `~/.config/idetea/syntaxes/` (read when the IDE opens).
- Find and replace, go to line, undo/redo, multi-cursor, code folding and an optional vim mode.
- Column selection: `Shift+Alt+drag` or drag with the middle button gives one cursor per line, each with its part
  selected (tabs and wide characters keep the rectangle straight); `Ctrl+Shift+Alt+arrows` grows it from the keyboard.
  `Ctrl+Alt+Up`/`Down` adds a cursor above/below and keeps the column on screen past short lines.
- Temporary editor zoom (`Ctrl+=` / `Ctrl++`, `Ctrl+-`, `Ctrl+0` or `Ctrl+wheel`), shared by open tabs and splits;
  the terminal and the configured base size stay unchanged.
- Markdown and SVG preview next to the editor (`Ctrl+Shift+V` or the button on the tab bar), updated as you type.
- Images (png, jpg, gif, webp, bmp, ico…) open in a tab, with mouse-wheel zoom and drag.
- PDF opens in a tab (rendered by `hayro`, pure Rust), with zoom and fit to width.
- CSV, TSV and JSONL open as a table (the button on the tab bar or `table.toggle` goes back to the text): sort and filter
  without touching the file; edit a cell and only that field changes in the text (quotes kept, `Ctrl+Z` undoes it). In
  JSONL a cell takes JSON, and an invalid value is refused.
  Drag a column border to resize it; click row numbers (Shift extends) and `Ctrl+C` copies them as TSV,
  `Ctrl+Shift+C` as CSV. `[table] max_mb` (default 50) sets the size limit.
  Rows and columns from the bar: *+ Row* after the selected one, *Delete rows* (or `Delete` on the picked rows),
  *+ Column* and *Delete column*; two clicks on a column name rename it (in JSONL, the key in every object). Each is
  one step in undo, and the rest of the text stays as it was.
- Keeps CRLF. Files in other encodings open and save in their own encoding (BOM, UTF-16, `.editorconfig` `charset`,
  a guessed CJK encoding such as Shift_JIS, GBK, Big5 or EUC-KR when the text confirms it, else
  `[editor] fallback_encoding`, default `windows-1252`); click the encoding on the status bar to reopen or save
  with another one. A character that does not fit is refused on save, never turned into `?`. Binary files are not opened.
- Big files: a 50 MB file opens in under 0.1 s. A file with one giant line (minified JSON or JS) opens in a light
  mode, without colors and with wrapping, so the window does not freeze.
- Optional on save: trim trailing whitespace, final newline, format with the language server. An `.editorconfig`
  in the project wins.

## Project

- **File tree:** create, rename and delete (to the trash), reveal the current file, git colors (modified, new,
  conflict, ignored).
- **Project search** as you type, respecting `.gitignore`, with regex, whole word and match case. Right-click a folder or file to search only there (a chip in the panel clears it). Files to include and files to exclude are comma-separated globs (`src/**`, `*.test.rs`), tucked behind Filters. Each hit is highlighted; a replace preview strikes the old span and highlights the new one. Up and Down move through results, Enter opens the line, Left and Right collapse a file. `F4` and `Shift+F4` jump to the next and previous match even from the editor. Context lines come from `[search] context_lines` (default 0) and a button in the panel. The last 20 queries stay in the history.
- **Right-click menus** on the tree, the tabs and the files in the git panel.
- **Tasks** (`Ctrl+Shift+B`): your own commands from the config, plus what the IDE finds in the project (cargo,
  `package.json` scripts, Makefile targets, `build.zig` steps), with the output in the terminal. MoonBit modules also
  get `moon check`, `build`, `test` and `fmt --check`, run from the `moon.mod` closest to the active file.
- **New project** ("Project: new…" or `idetea new <folder>`): folder, git, the agent skills of a template (empty,
  Rust, website, Python, FastAPI) and an initial request in `AGENTS.md`. See [skills.md](skills.md).

## Languages (LSP)

- Errors and warnings (wavy underlines and diagnostic hover in the editor, problems panel and a count on the status
  bar), completion, go to definition, format.
- Code actions (`Ctrl+.`): the quick fixes and refactorings the server offers for the error or the selection (a
  missing import, generate a function, extract a variable), the recommended one first. Underlines follow the text
  you edit until the server sends new diagnostics.
- Inlay hints: the inferred type of variables and the parameter names in calls, in gray inside the code. The cursor
  steps over them and they are never saved. On by default; `Ctrl+Alt+I` turns them on and off, `[lsp] inlay_hints =
  false` for good.
- Semantic colors: the language server tells what each name is, and parameters, fields, function calls, types,
  modules and mutable variables get their own colors over the grammar's: the theme's, or the IDE's own when the theme
  does not set them apart (ordinary local variables keep the grammar's color). On by default; `[lsp]
  semantic_tokens = false` turns them off.
- Go to implementation (`Ctrl+F12`) and to type; with several results, the list goes to the panel.
- Find references (`Shift+F12`, or `Ctrl+click` on the declaration) grouped by file, and back/forward after each
  jump (`Alt+←` / `Alt+→`, or the mouse side buttons).
- Call hierarchy (`Alt+Shift+H`): who calls a function, and what it calls, as a tree that loads as you open it.
- Outline panel (`Alt+7`): functions, structs, methods and fields of the file, showing what is public, private or
  restricted (`pub(crate)`, `protected`…), with the symbol under the cursor highlighted.
- Breadcrumbs above the editor: `project › folder › file › impl App › fn update`, the path and the symbols where the
  cursor is. A folder shows the file in the tree; a symbol jumps to it. `[editor] breadcrumbs = false` turns them off.
- Code font: JetBrains Mono comes built in; any installed font works (`[editor] font = "Fira Code"`), with its
  ligatures. Weight and line height too (`font_weight`, `line_height`), also in Settings → Appearance. The editor,
  its line numbers and the terminal use the same font.
- File icons by language and type (the Seti set from VS Code, built in, plus the IDE's own icons for Hare and
  MoonBit) in the file tree, tabs, Ctrl+P, breadcrumbs,
  search results and the git panel. `[ui] file_icons = "none"` (or Settings → Appearance) goes back to one icon for
  every file.
- Shift+click extends the selection from the last click (or from the cursor, after moving it with the keyboard).
- Word by word: `Ctrl+Left/Right` moves (with `Shift`, selects), `Ctrl+Backspace/Delete` deletes. `Home` goes to the
  first character of the line, then to column 0. `Shift+Tab` removes indentation.
- VS Code keys where they used to differ: fold/unfold the block at the cursor with `Ctrl+Shift+[` / `]`, reopen the
  last closed tab with `Ctrl+Shift+T`, bottom panel with `Ctrl+J`, terminal with `` Ctrl+` `` or `Ctrl+'`.
- Already set up: rust-analyzer, clangd, pyright, typescript-language-server, gopls, lua-language-server, zls (Zig),
  `zx lsp` ([Ziex](https://ziex.dev); without the `zx` CLI, a Ziex project builds its own server with `zig build`),
  `hare-lsp -S` and `moon lsp`. Just install the server; you can change the command, disable it or add others in the
  config. Hare's server is limited to parsing diagnostics, definition, hover and document symbols; MoonBit support
  covers `.mbt`, `.mbti` and `.mbt.md` (Markdown with MoonBit blocks), subject to the capabilities of the installed toolchain. Per-language details:
  [languages.md](languages.md).

## Terminal

- Integrated terminal (alacritty) in the bottom panel, with the theme's colors and font.
- Several shells in tabs ("Terminal 1", "Terminal 2"…), plus the task's own tab; `+` opens one, `×` closes it,
  `exit` closes the tab.
- Shell shortcuts (`Ctrl+C`, `Ctrl+W`…) go to the shell; the IDE's `Ctrl+Shift` shortcuts keep working.
- Each tab shows a dot with its state: running, new output you haven't seen, asking for your attention (the bell,
  or an agent's hooks) and, when it ends, the exit code (green or red); hovering explains it. Shell tabs take the
  title the shell sets.
- Agents reach their own tab: every tab gets `IDETEA_TERMINAL`, and the Claude Code hooks installed by
  `idetea mascot setup-hooks` mark the tab where the agent runs when it asks for permission or finishes its turn.
- `Ctrl+Shift+PgDn` / `Ctrl+Shift+PgUp` move between terminal tabs, also from inside the terminal. *Terminal: go
  to…* lists the tabs with their state; *Terminal: next tab waiting for you* jumps to the next one that needs you.
  Double-click a tab (or *Terminal: rename tab*) to name it.
- Closing an agent or a task that is still running asks first.
- Two terminals side by side (`Ctrl+Shift+5` or the split button); click or type in one to give it the focus.
- A terminal can move to an editor tab, next to the code and with the full height (*Terminal: move to the editor*,
  or the ↗ button in the panel bar): same program, with its state dot on the tab. It takes part in the split editor
  and `Ctrl+PgUp/PgDn`; its tab menu has *Move to the panel* and *Rename*. Closing the tab ends the terminal (a
  running agent asks first). The launcher lists each agent also "in the editor"; `[agents] open_in = "editor"`
  makes that the default. Terminals come back where they were when the IDE reopens.
- The *Runs* panel (the tree icon, or *Terminal: runs*) shows what each terminal is running, an agent's commands
  included: the process tree with command, time, CPU, memory and listening ports (a port opens in the browser).
  Processes that left the tree (`nohup`, `setsid`) still show, found by the tab's `IDETEA_TERMINAL`. *Stop* sends
  SIGTERM and becomes *Force* if the process is still there 3 s later; stopping a whole terminal or a process outside
  the tree asks first. With the hooks from `idetea mascot setup-hooks`, each Claude Code command shows the short
  description the agent gave it. The status bar counts the runs. Linux and macOS (ports: Linux only).
- Find in the terminal (the magnifier, or *Terminal: find*): plain text, newest match first.
- `[terminal] scrollback` sets how many lines each tab keeps (10000 by default).
- `Ctrl+click` (`Cmd+click` on macOS) follows what the terminal shows. A file path (`src/main.rs:42:5`, rustc's
  `-->`, Python's `File "x.py", line 3`, Node's `at f (x.ts:8:2)`, `x.cs(10,5)`) opens in a tab at that line, but
  only if the file exists; relative paths are looked up in the shell's current folder, the folder the tab opened in
  and the project root. A folder of the project is shown in the tree. `http(s)` and `mailto` links, and OSC 8 links
  (`ls --hyperlink`, `gh`), open in the system; other schemes (`ssh:`, `magnet:`) are copied instead. While `Ctrl`
  is held, a box shows where the link leads.
- A thin scrollbar on the right of each terminal, in its own strip so it never covers text: drag the thumb, or click
  the track to move a page. It hides on the alternate screen (vim, less, htop).
- Terminal tabs come back when the IDE reopens: shells by themselves, with their names; agents opened by the
  launcher only after you say so (*Resume all*, *Choose…*, *No*, or later *Terminal: resume agents from the last
  session*). Claude Code and Codex come back to the same conversation; other agents start a new one.
- Any other agent comes back to its conversation too when its launcher says how: `"My agent" = { command =
  "my-agent", resume = "my-agent --continue" }` in `[agents.launchers]`.
- Shells reopen in the folder they were in (Linux and macOS), and the tab that was on screen and the split come
  back too.
- `[terminal] keep_scrollback = true` keeps the last lines of each tab when the IDE closes and shows them above
  the new prompt, once. Off by default: a terminal holds passwords and tokens. The text stays outside the project,
  readable only by you.
- `[terminal] persist` (on by default; Linux and macOS) runs the terminals (shells, agents, the task and agent
  requests) in a separate process (`idetea pty-host`), so they keep running when the IDE closes, crashes or is
  reinstalled. When you reopen the project, each tab reconnects to the same program and shows its screen, without
  asking. Terminals that no tab claims (after a crash) are listed on opening, to reconnect or end. Closing a tab ends
  its program; a terminal with no IDE attached for `[terminal] persist_days` (7 by default) is ended. `idetea status`
  lists the project's terminals in the host. `persist = false` (and Windows, for now) closes the terminals with the
  IDE.

## Git

- Branch, commits ahead/behind and number of changes on the status bar.
- Panel with stage/unstage per file or all, colored diff, commit, discard changes (with confirmation).
- Push, pull and fetch. The IDE never waits for a password: it uses your ssh agent or your git credential helper.
- Marks in the editor margin on lines added, changed or deleted since the last commit; a click on a mark shows the
  old lines and can undo them.
- Author and commit of the cursor line (blame) on the status bar, with details and a button to copy the hash.
- Switch or create a branch from the palette (*Git: switch branch*).
- Uses the installed `git`, so your config, hooks and credentials apply.

## Debug

- Breakpoints with a click on the line number (`F9`); they move with the text as you edit.
- `F5` builds and runs: in Rust projects it uses `cargo build` and finds the executable; in Zig projects,
  `zig build` and the executables in `zig-out/bin`; in MoonBit modules, `moon build --target native -g`
  (experimental, see [languages.md](languages.md#moonbit)); elsewhere, a `[debug]`
  section in the config says the program, the arguments and the build command.
- Step over, into and out (`F10`, `F11`, `Shift+F11`), pause and stop, with the current line marked in the editor.
- Panel with the call stack (click to go to the frame), variables as a tree, and the program's output.
- Uses `gdb` 14 or newer (Rust, C, C++, Zig and, experimentally, MoonBit), or `lldb-dap` on macOS.

## Databases

Off by default: turn on **database** in Settings, Extensions. Design and limits:
[rfc/0032-banco-de-dados.md](rfc/0032-banco-de-dados.md) (in Portuguese).

- **Connections** to PostgreSQL, MySQL, MariaDB and SQLite, in the Database panel on the left. The form opens in an
  editor tab, fills itself from a pasted URL and tests the connection before you save.
- **Schema tree:** click a connection to see its schemas, tables, columns, keys and indexes. "See the rows" in a table's
  menu opens its content.
- **Run SQL** from any `.sql` file with `Ctrl+Enter`: the statement at the cursor, or the selection. Each file remembers
  its connection, always shown in the status bar (click to change). You can cancel a running query.
- **Results** in the bottom panel, read-only: sort, filter, copy, 500 rows at a time. Save as CSV, TSV or JSONL writes the
  whole result without running the query again.
- **Asks first** when the connection can write and the statement is an `UPDATE` or `DELETE` without `WHERE`, a `DROP` or
  a `TRUNCATE`.
- **Passwords** go to the system keychain (Secret Service, macOS Keychain, Windows Credential Manager), come from an
  environment variable, or are not kept. They never go into a file. Connections are in `connections.toml`, next to
  your user config; a project cannot define or change them.
- **Encryption (TLS)** is on and checks the server certificate by default, except for a server on this machine. You can
  give a `.pem` with your own authority.
- **Read only** is the default for a new connection. It avoids mistakes; for a guarantee, use a database user that can
  only read. The IDE never connects on its own.
- **Agents can query too**, with `idetea db list`, `schema`, `query` and `add`. They never see a password. Each
  connection has its own access, which only you change: **off** (agents do not know it exists), **ask** (the default:
  each query waits in the Database panel, with the whole SQL, until you allow it) or **allowed to read** (only while the
  connection is read-only). Queries are read-only unless the agent asks to write, and that always needs your approval.
  Rows go to the agent and its provider. The panel lists what agents queried: the SQL, never the data.
- `idetea db add` only proposes a connection: you review it in the form, type the password and save. After turning the
  extension on, run "Interfaces: teach this project's agents" again to add these commands to the instructions.

## Working with agents

All of it is plain files in the project's `.idetea/` folder, so any agent that reads and writes files can use it.
"Interfaces: teach this project's agents" writes the instructions into `AGENTS.md` and `CLAUDE.md`.

- **Interfaces panel** (`.idetea/ui/<name>.json`): the agent writes a document, the IDE shows it as a form (text,
  Markdown, select, checkbox, input, buttons, steps for manual tests, files to edit, images, galleries, animated
  sprites, sounds with waveform and peak level, tables to pick rows from) and writes your answer to `.idetea/ui/responses/`. The panel shows
  whether the agent is still waiting. Format: [docs/interfaces/formato.md](interfaces/formato.md).
- **Agent terminals** (`.idetea/agents/<name>.json`): the agent asks for a terminal with a command; the IDE shows
  the whole request in a "terminal request" tab and runs it only after you allow it. Progress goes to
  `<name>.status.json` (`pending`, `running`, `exited` with the code, `refused`, `closed`, `invalid`, `lost`);
  deleting the request stops the terminal (if the command already ended, the tab stays until you close it).
- **Approve a batch:** with two or more requests waiting, the tab lists them all, each complete, with **Allow all**
  and **Refuse all**; only the copies on screen run, each in its own tab. `idetea run --wait a b c` waits for a batch
  and prints each one's code.
- **Allow list:** `[agents] allow = ["npm run dev", "claude *"]` in your user config runs those commands without
  asking: the exact command, or a prefix followed only by plain arguments (no `;`, `&`, `|`, `$`, backticks,
  redirections…). In a project config it is ignored, with a warning.
- **Start an agent** (`Ctrl+Shift+A`, also on the welcome screen): the coding agents found on the PATH (Claude
  Code, Codex, Gemini CLI, OpenCode, Aider, Cursor Agent) plus your own `[agents.launchers]`, in a terminal tab in
  the project folder or in a new worktree (`.idetea/worktrees/launch-<branch>`, removed when the tab closes if it is
  clean; the branch stays). `[agents] default` comes first. Launchers only count in your user config. If
  `AGENTS.md`/`CLAUDE.md` lacks this IDE's instructions, it asks first: write them, just open, or don't ask again
  in this project.
- **First message** (RFC 0030): the first time each agent opens from the launcher in a project with the panel
  instructions, it starts with a short message asking it to use the Interfaces panel and confirm there that it is
  ready. It goes as an argument (`claude "…"`, `codex "…"`, `opencode --prompt "…"`, `gemini -i "…"`), or a launcher's
  `prompt = "x --ask {}"`; otherwise it is pasted without Enter. Never on a resumed conversation. `[agents]
  first_message` changes the text (`""` turns it off); "Agents: send the first message the next time they open" resets it.
- **Send context to the agent** (`Ctrl+L` in the editor): the cursor location (or the selection, with the text in
  a code block) and the problems on those lines, pasted into the agent tab on screen or the last one used, not sent.
  With no agent tab, it opens the launcher first. A right click in the Problems panel sends one problem.
  `idetea agent [name] [--worktree <branch>]` asks for an agent tab from a terminal (`--list` shows them).
- **Project memory:** the instructions also teach a shared memory in plain files under git: facts in `docs/memory/`
  (one per file, with an index the agents read first) and architecture decisions as ADRs in `docs/decisions/`. Any
  agent that reads `AGENTS.md`/`CLAUDE.md` uses it. See [project-memory.md](project-memory.md).
  The **Project memory** panel lists facts and decisions with search, opens and deletes them, and warns about stale
  facts, paths that no longer exist and things that look like credentials. In the Interfaces history, **Record as a
  decision** turns an answered question into an ADR.
- **Helpers in their own worktree:** `"worktree": "<branch>"` runs the command in `.idetea/worktrees/<name>` on that
  branch. Every command gets `IDETEA_ANSWER`, a file in the main project for the answer. Deleting the request
  removes the worktree if it has nothing uncommitted; the branch always stays.
- **Commands for agents:** `idetea ask` (a question in the panel, waiting for the answer), `idetea run` (a terminal,
  waiting for the end and the helper's answer), `idetea status` (what you have open, unsaved changes, the cursor) ,
  `idetea open file:line` (shows you a file), `idetea history` (what you answered in the panel) and `idetea mascot`
  (real-time mascot state and speech bubble). They do the file work above in one call, with the same approvals.
- **Reactive mascot (Tea):** a pixel-art teacup card in the bottom-right corner (collapsible into the status bar, or
  toggled via the command palette) that watches `.idetea/` in real time (`idle`, `working`, `thinking`, `attention`,
  `celebrating`, `error`, `sleeping`, plus interactive `curious` and `annoyed` expressions when hovered, double-clicked
  or poked). Each situation has several short lines; the same line is not shown twice in a row. It also notices a file
  save, the debugger's build finishing or failing, a long idle (it dozes, and wakes when you come back) and the time
  of day, including a gentle late-night hint to rest. Clicking the speech bubble opens the Interfaces, Terminal or
  Problems panel and never steals focus. It also speaks once about a disk conflict with unsaved edits, a git
  conflict, a finished terminal task, a debug session that ended, a character the encoding can't hold, and a
  replace-all. Warnings and errors that just cleared show only when `chatty` is `chatty`. Settings writes the
  same switches. `idetea mascot setup-hooks` installs Claude Code hooks in the project and leaves hooks already
  there. With `[mascot] tips = true` (and `chatty` not `quiet`) it occasionally
  mentions a real shortcut. `[mascot] chatty` is `quiet`, `normal` or `chatty`. Agents or hooks can also drive it
  directly via `idetea mascot <state> [--text "…"] [--source <name>] [--ttl <secs>]`, and custom sprite packs work via
  `.idetea/mascot/mascot.toml` or `~/.config/idetea/mascots/<pack>/mascot.toml` (`[mascot] enabled = true`).
- **Select and copy text:** "Select text" at the top of an interface (open or in the history) shows its texts in a
  read-only editor: select with the mouse, copy with Ctrl+C; "Show formatted" goes back.
- **Better decisions in the panel:** a `select` option (or `gallery` item) can be `recommended`, with a `note` on why; `number` and `slider` give a JSON number with `min`, `max` and a warning out of range; `show_if` shows a component only when another field has a value (a plain comparison, never an expression), and a hidden field does not hold the button; `columns` puts up to 4 components side by side, back to one under the other in a narrow panel.
- **Attachments in the answer:** next to the comment, *Attach IDE screenshot* (the IDE window only, when you click) and *Attach file…* (up to 8 MB). You see a thumbnail and can remove it before answering; the IDE copies it into `.idetea/ui/responses/<name>/anexos/` and the answer lists it, so the agent reads it without access outside the project. A button with `"attach": "screenshot"` waits for one.
- **History of the questions:** the IDE keeps every question, your answer, your comment and when the agent read
  it, in `.idetea/history/` (out of git, until you clear it). The **Interfaces history** panel on the left (hidden
  by default) lists the open questions first, then the answered ones by day, with search; an entry opens read-only,
  as you answered it.
- **Fix this project** ("Interfaces: fix this project"): puts `.idetea/` back in a usable state after a crash or a
  bad edit. **Skills:** `idetea skills` installs agent skills from a git repository into the project
  ([skills.md](skills.md)).

Details (in Portuguese for now): [terminais-de-agente.md](terminais-de-agente.md), [skills.md](skills.md).

## Interface

- Command palette with every command and its shortcut (`Ctrl+Shift+P`).
- Help (`F1`) with all current shortcuts and a short guide.
- Settings (`Ctrl+,`): appearance (including the mascot), extensions, shortcuts (records the key you press) and language servers.
- Activity bar to show and hide panels; panels resize with the mouse.
- Welcome screen when no file is open: new file, open file or folder, recent files and projects, and the main
  shortcuts. Typing or `Ctrl+N` brings back an untitled editor.
- Panels as rounded islands over a darker background, with thin pill scrollbars that fade when the mouse is away;
  `[ui] style = "classic"` keeps everything on one background, split by lines. The palette, menus and dialogs slide
  in softly; `[ui] animations = false` turns that off.
- Interface in Portuguese, English, Spanish, French, German, Italian, Japanese and Simplified Chinese
  (`[ui] language`, or the system's). It takes effect after restarting the IDE.

## Not losing work

- Closing a tab or quitting with unsaved changes always asks first.
- Deleting a file sends it to the system trash.
- Files changed outside the IDE (terminal, `cargo fmt`, another editor, `git checkout`) are noticed: the tree and
  git refresh, tabs without changes reload, and tabs with changes are kept, with a warning.

## Main shortcuts

| Shortcut | What |
|---|---|
| `Ctrl+P` | Open a file by name |
| `Ctrl+Shift+P` | Command palette |
| `F1` | Help: every shortcut and the guide |
| `Ctrl+,` | Settings |
| `Ctrl+O` / `Ctrl+S` / `Ctrl+Shift+S` | Open / save / save as |
| `Ctrl+B` | Show/hide the file tree |
| `Ctrl+Shift+F` | Search in the project |
| `F4` / `Shift+F4` | Next / previous search result |
| `` Ctrl+` `` / `Ctrl+'` | Terminal |
| `Ctrl+Shift+PgDn` / `Ctrl+Shift+PgUp` | Next / previous terminal tab |
| `Ctrl+Shift+5` | Split the terminal |
| `Ctrl+Shift+T` | Reopen the last closed tab |
| `Ctrl+Shift+G` | Git |
| `Ctrl+Shift+M` / `F8` | Problems / next problem |
| `F12` | Go to definition |

All of them can be changed in the settings or in `~/.config/idetea/config.toml`.

## Building from source

```sh
git clone https://github.com/fabiocmazzo/idetea && cd idetea
cargo build --release      # executable in target/release/idetea
```

With [`just`](https://github.com/casey/just), `just run` also installs the icon for your desktop panel. In a
terminal, `idetea .` opens the IDE and gives the prompt back; `idetea -f .` stays attached (with the logs).

## Roadmap

- [x] Editor, tabs, themes, palette, TOML config, file tree, status bar.
- [x] Project search, LSP, problems panel, integrated terminal.
- [x] Git (including push/pull), context menus, help, settings, icons, resizable panels.
- [x] Debug with gdb: breakpoints, stepping, call stack and variables.
- [x] Agents: Interfaces panel, agent terminals, allow list, helpers in worktrees, new project with skills.
- [ ] Third-party plugins in WASM, without rebuilding the IDE (a prototype exists behind the `plugins` feature).
- [ ] More debug adapters (codelldb, debugpy, delve…).
- [x] Encodings other than UTF-8.
- [ ] A 3-way merge view; stash from the UI.

The detailed plan, phase by phase, is in [SPEC.md](../SPEC.md) (in Portuguese).
