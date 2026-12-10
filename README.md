# femmeSoul

*[Русская версия](README.ru.md)*

A desktop companion for [Claude Code](https://claude.com/claude-code). A character sits on top of your desktop and changes emotion depending on what Claude is doing: thinking, writing code, running commands, hitting an error, waiting for your answer.

- Only the character catches the mouse: everything around it is click-through. Drag her anywhere.
- Starts by itself together with Claude Code (can be turned off).
- Bring your own art: any GIF / WebP / APNG / PNG per emotion.
- Settings from the tray icon: size, opacity, which picture for which emotion, timings, language (12 languages).

## Install

Download the latest build from the [Releases page](https://github.com/snake7071/femmeSoul/releases/latest).

**Linux** (any distro, x86_64), one command:

```sh
curl -fsSL https://raw.githubusercontent.com/snake7071/femmeSoul/main/install.sh | sh
```

It unpacks the app into `~/.local/share/femmesoul`, adds a menu entry and starts it. Alternatively take the `.deb` (Debian/Ubuntu) or `.rpm` (Fedora) from Releases.

**Windows:** run the `.exe` installer. SmartScreen may warn about an unknown publisher: *More info → Run anyway*.

**macOS:** open the `.dmg` and drag femmeSoul to Applications. The app isn't signed, so the first time run `xattr -cr /Applications/femmeSoul.app` in Terminal (or right-click → Open).

That's it. On first start femmeSoul connects itself to Claude Code (it adds its hooks to `~/.claude/settings.json` and keeps a backup next to it as `settings.json.bak-femmesoul`). Start a Claude Code session and she'll react.

> Windows and macOS builds are produced by CI but tested less than Linux. Reports welcome.

## Add a character

No art is bundled. Open **Settings → Emotions → Open sprites folder** and drop in your pictures:

- either name them after the emotions: `idle.gif`, `thinking.webp`, `coding.png`, …
- or use any names and pick a file for each emotion in Settings (with live previews and a **Show** button).

Supported: `gif`, `webp`, `apng`, `png`, `jpg`, `svg`. Animated WebP with transparency looks best. Without a picture an emotion falls back to `idle`, and without `idle` to a coloured placeholder.

| Emotion    | When                                          |
|------------|-----------------------------------------------|
| thinking   | a prompt was sent / between tools             |
| coding     | Edit, Write, MultiEdit, NotebookEdit          |
| reading    | Read, Grep, Glob, WebFetch, WebSearch         |
| running    | Bash                                          |
| delegating | Agent / Task                                  |
| error      | a tool failed (stays at least 3 s)            |
| waiting    | Claude needs your answer or permission        |
| done       | Claude finished; turns into idle after 10 s   |
| idle       | nothing is happening                          |
| sleepy     | 5 minutes without activity                    |

Sprites folder: `~/.config/femmesoul/assets` on Linux, `~/Library/Application Support/femmesoul/assets` on macOS, `%APPDATA%\femmesoul\assets` on Windows.

## Settings

Tray icon → **Settings…** (or `curl -X POST 127.0.0.1:47821/settings`, handy for a keybind). Everything applies immediately.

- **Appearance:** language, size (40–300 %, her feet stay in place), opacity, *move back to screen corner*.
- **Claude Code:** connect / disconnect (adds or removes the hooks), *launch together with Claude Code*: when a session starts and femmeSoul isn't running, it starts.
- **Emotions:** a file per emotion with previews.
- **Behaviour:** minimum time per emotion, how long an error stays, done → idle and idle → sleepy delays.

## Uninstall

1. Settings → uncheck **Connected to Claude Code** (removes the hooks).
2. Remove the app. Installed with the script: `rm -r ~/.local/bin/femmesoul ~/.local/share/femmesoul ~/.local/share/applications/femmesoul.desktop`; otherwise uninstall it like any other app.
3. Optionally delete the settings folder (the parent of the sprites folder above).

## Linux notes

On Hyprland (and other wlroots compositors with layer-shell) femmeSoul runs as a layer-shell surface: it's on every workspace, never takes focus, and clicks around the character go through. It needs `gtk-layer-shell` (bundled in the release; otherwise the `libgtk-layer-shell0` / `gtk-layer-shell` package). Without it, or on GNOME/KDE, it falls back to a normal always-on-top window.

To skip the open animation on Hyprland:

```lua
hl.layer_rule({match = {namespace = "^(femmesoul)$" }, no_anim = true})
```

`FEMMESOUL_NO_LAYER=1` forces the regular window.

## How it works

```
Claude Code ──hook──> femmesoul hook ──POST 127.0.0.1:47821/event──> overlay (Tauri)
```

Claude Code runs `femmesoul hook` for every event. It forwards a short summary to the running overlay in under 100 ms and never fails Claude (all errors are ignored). If the overlay isn't running and a session starts, it launches it.

Environment variables: `FEMMESOUL_PORT` (default 47821), `FEMMESOUL_ASSETS` (sprites folder), `FEMMESOUL_NO_LAYER`.

## Build from source

Requirements: Node 20+, Rust, and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS.

```sh
npm install
npm run tauri dev     # run
npm test              # emotion state machine tests
npm run tauri build   # installers in src-tauri/target/release/bundle
```

Releases are built by GitHub Actions when a `v*` tag is pushed (`.github/workflows/release.yml`).

Art from commercial games is fine for personal use, but don't commit it to a public repository.
