# Nmux

A persistent desktop home for Claude Code. Sessions run in real terminals that
belong to Nmux, so closing VS Code (or the Nmux window) never kills them.

Nmux is written in Rust and modelled on [Herdr](https://herdr.dev): a
workspace per project, tabs inside it, split panes inside a tab, and a state
for every agent (needs you, working, done, idle).

- Panes run in a background server, so closing the window stops nothing. The
  layout is saved; after a restart panes come back stopped and resume on request.
- Resume: Nmux owns each Claude session ID, so a stopped pane continues its
  conversation. If there is nothing to resume, it starts a new one.
- Cloud tasks: `claude --cloud "<task>"` from a workspace, then "Teleport" to
  bring the cloud session into a local pane.
- Files panel: the workspace folder as a tree, with preview, open, reveal and
  "type this path into the pane". Right-click a row (or the empty space) for
  new file, new folder, rename, delete, copy path and upload; `F2` renames and
  `Delete` deletes the focused row. Upload picks files or folders, or drop
  them onto a folder in the tree; if names are taken it lists them and asks
  before replacing them.
  Delete goes to the Recycle Bin on this computer. Every action is followed
  by a message with an Undo button, and `Ctrl+Z` undoes the latest one
  (outside a terminal or text box): new, rename, delete, upload (what an
  upload replaced comes back too) and download. The workspace folder itself cannot be renamed or
  deleted.
- Ports panel: ports your panes listen on (open in the browser), and SSH port
  forwards (`ssh -L`) to other machines.
- Changes panel: git branch, changed files with line counts, and diffs.
- Paste a copied image, or drop files, into a pane: the agent gets the path.
- Machines: "Add machine" lists the hosts in your `~/.ssh/config` (or type a
  target), checks that it connects, and you open workspaces on it next to the
  local ones. A remote pane is your own `ssh` in a terminal, so your
  config, keys and prompts work as usual. With tmux on the machine, panes
  keep running when the connection drops or Nmux closes. Nmux reconnects by
  itself: it tries again after a few seconds, then every 30, until the
  machine answers, and a pane that had lost its connection comes back when
  Nmux starts. Ports, Changes and Files work
  there too, and Files can go to any folder on the machine. Wherever you type
  a folder on a machine (a new workspace, the Files path bar), Nmux suggests
  the folders that match as you type, at any depth: arrows to choose, `Tab` or
  `Enter` to complete. Files on a machine has the same actions, plus Download,
  which saves a file or folder into this computer's Downloads folder. Uploads
  and downloads go through your `ssh` and need `tar` on the machine. Delete on
  a machine moves the item to `~/.nmux-trash` there, where Undo finds it; items
  older than 7 days are cleared the next time something is deleted.
- Run `claude` in a shell pane and it is shown and tracked as a Claude Code
  pane until Claude exits. If Nmux closes first, the pane resumes that
  conversation.
- What was running when Nmux shut down starts again when it opens: Claude
  panes resume their conversations, shells open in their folders.
- Other agents: run Codex, OpenCode, Gemini CLI, GitHub Copilot, Cursor Agent,
  Amp, Droid, Qwen Code and a dozen more in a shell pane and the pane is
  shown and tracked as that agent (needs you, working, done, idle) until it
  exits. This works on this computer, not yet on machines. The new tab menu,
  a workspace's right-click menu and the New tab and New workspace dialogs
  ("Other agent") also start any of these that is installed: it runs in a
  shell, which stays open when the agent exits. Codex and Pi are always in
  the new tab menu: if one is not installed, the tab installs it with
  `npm install -g` first (Gemini CLI, OpenCode, Qwen Code and Amp can be
  installed the same way from the dialog). Any program can
  also report its own state with OSC 7501, the Program Status Protocol:
  `printf '\e]7501;state=blocked:app=my-agent\e\\'` (`working`, `blocked`,
  `error`, `idle`, `done`, and `clear` to stop reporting).
  `nc explain n8` says which rule gave a pane its state. To change an agent's
  rules, put your own `<agent>.toml` (same format as
  `crates/nmux-core/manifests`) in the `agent-detection` folder of the data
  folder and restart Nmux; it replaces the built-in file for that agent.
- When an agent finishes a turn or needs an answer, Nmux plays a short
  sound, also for the pane you are looking at. For one you are not looking
  at it also shows a message with a "Go" button, or a system notification
  while Nmux is in the background. Settings turns each off.
- Jump: `Ctrl+B` `a` lists every pane in every workspace. Type to search by
  name, agent, tab, workspace or folder, `Tab` to filter by state, `Enter` to
  go there.
- Copy mode: `Ctrl+B` `[` moves a cursor through the pane's history with the
  keyboard: `h j k l`, `w b e`, `0 ^ $`, `g G`, `{ }`, `PageUp`/`PageDown`,
  `Ctrl+U`/`Ctrl+D`. `/` and `?` search (case matters only if you type a
  capital), `n`/`N` repeat. `v` or `Space` selects, `V` selects lines, `y` or
  `Enter` copies and leaves, `q` or `Esc` leaves.
- Worktrees: right-click a workspace, "Worktrees…". Create a checkout of a
  new or existing branch in `~/.nmux/worktrees/<repo>/<branch>` and open it as
  a workspace, go to one that is open, or remove one. Removing deletes the
  folder with `git worktree remove` and keeps the branch; it asks again
  before discarding uncommitted work. From a terminal: `nc worktree list`,
  `create <branch> [--base <ref>]`, `open <branch>`, `remove <branch>`.
- Keyboard: `Ctrl+B` then a key (`?` lists them). Everything is on the mouse
  too. Settings can make the first key `Ctrl+A` or `Ctrl+Space` instead.
  `T` and `W` rename the tab and the workspace, `D` closes the workspace,
  `Alt+1`–`9` jumps to that agent and `Shift+1`–`9` to that workspace.

## nc: talk to panes from a terminal

`nc` is Nmux's command-line tool (it is not netcat). Every workspace has a
number, shown in the pane header: `n8` is the first pane of workspace 8, `n8b`
the second. A workspace name works as well.

```bash
nc ls                              # running panes and their addresses
nc send n8 "what port does the API use?"
nc wait n8 && nc read n8           # wait for the agent, read its screen
nc run --bg claude "review src/x.rs"
nc --help
```

tmux's commands work in `nc` under their own names and flags: `new-session`,
`new-window`, `split-window`, `kill-pane`, `select-pane`, `send-keys`,
`capture-pane`, `list-panes`, `display-message`, `paste-buffer` and the rest
of `nc list-commands`. A session is a workspace and a window is a tab; `-t`
takes an address like `n8b` or tmux's `session:window.pane`, `%pane`,
`@window` and `$session`. Every pane also has a `tmux` command that is this
same tool, and the `TMUX` and `TMUX_PANE` variables, so scripts and tools
written for tmux open and drive panes in Nmux: Claude Code's agent teams
(`claude --teammate-mode tmux`) put each teammate in a pane. A command given
to `split-window`, `new-window` or `respawn-pane` runs in Git Bash on
Windows, as tmux commands are written for a POSIX shell. Commands about tmux's own
keys, options, layouts and copy mode have nothing to map to: `nc` refuses
them, and `tmux` ignores the ones that only change settings.

Machines get `nc` too. Each time Nmux checks a machine it puts a small `nc`
script in `~/.nmux/bin` there and adds that folder to the shell's `PATH`. In
a pane on the machine it is the same tool, sent over the pane's own SSH
connection to the Nmux on your computer. Outside a pane it runs the
machine's own `nc`. It needs `bash` on the machine.

A machine's `nc` reaches only the panes on that machine: it cannot read or
type into panes on your computer or on other machines, send raw requests,
or touch files here. To let an agent on a machine work with every pane,
right-click the machine and choose "Let its nc reach every pane"; whoever
can use that account on the machine can then drive your panes. Each pane's
link has its own secrets, kept in a file only that account can read, and
Nmux proves itself to `nc` before `nc` sends anything secret.

A message sent from one pane to an agent starts with who sent it and how to
reply, so agents in different workspaces can ask each other questions. `nc` is
on the PATH of every pane.

## Layout

```
crates/nmux-core     model, split layout, agent detection, input validation (no I/O)
crates/nmux-proto    messages between server and clients
crates/nmux-server   background server that owns the terminals; the nc client
src-tauri/           the window: a thin Tauri shell over the server
ui/                  React + xterm interface
```

## Build

Requires Rust, Node 22 or newer, pnpm 10, and `claude` on PATH.

```bash
cd ui && pnpm install && pnpm build && cd ..
cargo build --workspace && ./target/debug/nmux.exe
cargo test --workspace
bash scripts/dist-rs.sh        # installer in target/release/bundle/nsis/
```

`NMUX_DATA_DIR=<folder>` runs against a separate data folder. State lives in
`%APPDATA%/nmux-rs` otherwise. Claude keeps the transcripts in
`~/.claude/projects`.

Windows 11 is the tested platform. The earlier Electron version is in the git
history before commit `08d4b32`. Claude Code's detection rules are a reduced
port of Herdr's, and the other agents' rule files in
`crates/nmux-core/manifests` are Herdr's own, read by a reduced port of its
engine (Apache-2.0, licence in that folder).

## License

[MIT](LICENSE) © 2026 Nathan Collins
