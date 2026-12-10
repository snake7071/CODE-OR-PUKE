<p align="center">
  <img src="docs/banner.svg" alt="CODE OR PUKE — a drunk demon girl watches Claude Code work" width="100%">
</p>

<p align="center">
  <a href="https://store.steampowered.com/app/4150720/PUKEY_GODDESS_SHOT_TRICK/"><img src="https://img.shields.io/badge/Support_the_devs-Buy_PUKEY_GODDESS_SHOT_TRICK_on_Steam-e07aa8?style=for-the-badge&logo=steam&logoColor=white&labelColor=1a0f16" alt="Buy PUKEY GODDESS SHOT TRICK on Steam"></a>
</p>

<p align="center">
  <a href="docs/promo.mp4"><img src="docs/promo.webp" alt="Promo: she reacts to a Claude Code session" width="100%"></a>
  <br><sub>▶ 30 seconds with her · <a href="docs/promo.mp4">full-quality MP4</a></sub>
</p>

> [!IMPORTANT]
> **The character is borrowed.** The demon girl and her animations come from
> **[PUKEY GODDESS SHOT TRICK](https://store.steampowered.com/app/4150720/PUKEY_GODDESS_SHOT_TRICK/)**
> by **Alliance Arts** and **WHO YOU**. All rights to the art belong to them. This is an unofficial
> fan project, not affiliated with or endorsed by the developers; her sprites ship with the app as
> fan content and stay theirs. If she made you smile, buy the game — it's a few dollars and the devs deserve every shot. 🥃

<p align="center">
  <img src="https://img.shields.io/badge/for-Claude_Code-1a0f16?style=flat-square&labelColor=e07aa8" alt="for Claude Code">
  <img src="https://img.shields.io/badge/Linux_%C2%B7_Windows_%C2%B7_macOS-1a0f16?style=flat-square" alt="Linux, Windows, macOS">
  <img src="https://img.shields.io/badge/made_with-Tauri_+_Rust-1a0f16?style=flat-square&labelColor=e07aa8" alt="Tauri + Rust">
  <a href="https://github.com/snake7071"><img src="https://img.shields.io/badge/by-snake7071-e07aa8?style=flat-square&labelColor=1a0f16" alt="by snake7071"></a>
</p>

<p align="center"><i>🇷🇺 <a href="README.ru.md">Русская версия</a></i></p>

---

## ✝ The house rules

**Code or Puke** puts a drunk demon girl on top of your desktop and makes her watch
[Claude Code](https://claude.com/claude-code) work. Every tool call is a shot. She reacts to all of it:
leans in while Claude thinks, raises a glass while it writes code, panics when a command blows up,
stares at you when Claude needs an answer, and dozes off when nobody's drinking.

- 🥃 **She's only where she is.** Only her body catches the mouse — everything around her is click-through. Grab her and drag her anywhere.
- 🖱️ **Right-click her** to hide her or send her to a corner of the screen (you pick which in the settings). She comes back from the tray icon or when you launch femmeSoul again.
- 🕯️ **Shows up on her own.** Starts together with Claude Code (can be turned off).
- 🎭 **Any face you like.** One GIF / WebP / APNG / PNG per emotion, swappable from the settings.
- 🌍 **Speaks 12 languages.** English by default.

The app shows up as **femmeSoul** in your tray and menus.

## ✝ Her moods

Ten moods, one for everything Claude does. This is what each one looks like with the bundled sprites:

<table>
  <tr>
    <td align="center" width="20%"><img src="docs/moods/thinking.webp" alt="thinking" height="150"><br><b><code>thinking</code></b><br><sub>got your prompt<br>🤔</sub></td>
    <td align="center" width="20%"><img src="docs/moods/reading.webp" alt="reading" height="150"><br><b><code>reading</code></b><br><sub>reads, greps, searches<br>👀</sub></td>
    <td align="center" width="20%"><img src="docs/moods/coding.webp" alt="coding" height="150"><br><b><code>coding</code></b><br><sub>edits files<br>🍸 raises a glass</sub></td>
    <td align="center" width="20%"><img src="docs/moods/running.webp" alt="running" height="150"><br><b><code>running</code></b><br><sub>runs a command<br>🥃 bottoms up</sub></td>
    <td align="center" width="20%"><img src="docs/moods/delegating.webp" alt="delegating" height="150"><br><b><code>delegating</code></b><br><sub>hands work to subagents<br>👉👉</sub></td>
  </tr>
  <tr>
    <td align="center" width="20%"><img src="docs/moods/error.webp" alt="error" height="150"><br><b><code>error</code></b><br><sub>a tool failed · stays ≥ 3 s<br>🤮</sub></td>
    <td align="center" width="20%"><img src="docs/moods/waiting.webp" alt="waiting" height="150"><br><b><code>waiting</code></b><br><sub>needs your answer<br>🫵</sub></td>
    <td align="center" width="20%"><img src="docs/moods/done.webp" alt="done" height="150"><br><b><code>done</code></b><br><sub>finished · idles after 10 s<br>🎉</sub></td>
    <td align="center" width="20%"><img src="docs/moods/idle.webp" alt="idle" height="150"><br><b><code>idle</code></b><br><sub>doing nothing<br>😌</sub></td>
    <td align="center" width="20%"><img src="docs/moods/sleepy.webp" alt="sleepy" height="150"><br><b><code>sleepy</code></b><br><sub>quiet for 5 minutes<br>💤</sub></td>
  </tr>
</table>

## ✝ Pour the first shot — install

Grab the latest build from **[Releases](https://github.com/snake7071/code-or-puke/releases/latest)**.

<table>
<tr><td><b>🐧 Linux</b><br><sub>any distro, x86_64</sub></td><td>

```sh
curl -fsSL https://raw.githubusercontent.com/snake7071/code-or-puke/main/install.sh | sh
```

Unpacks to `~/.local/share/femmesoul`, adds a menu entry and starts her. No FUSE needed.
Prefer packages? `.deb` (Debian/Ubuntu) and `.rpm` (Fedora) are in Releases.

</td></tr>
<tr><td><b>🪟 Windows</b></td><td>

Run the `.exe` installer. SmartScreen may complain about an unknown publisher: <i>More info → Run anyway</i>.

</td></tr>
<tr><td><b>🍎 macOS</b></td><td>

Open the `.dmg`, drag femmeSoul to Applications. The app isn't signed, so once run
`xattr -cr /Applications/femmeSoul.app` (or right-click → Open).

</td></tr>
</table>

**That's it.** On first start she hooks herself into Claude Code (adds her hooks to
`~/.claude/settings.json`, leaving everything else alone and keeping a backup as
`settings.json.bak-femmesoul`). Start a Claude Code session and watch her drink.

> [!NOTE]
> Windows and macOS builds come straight from CI and are tested less than Linux. Bug reports welcome.

## ✝ Dress her up — sprites

She comes dressed: on first start the bundled sprites are copied into the sprites folder (only if it has
no pictures yet, so your own art is never overwritten). To swap them, open **Settings → Emotions → Open
sprites folder** and drop your pictures in:

- name them after the emotions — `idle.gif`, `thinking.webp`, `coding.png`, … — **or**
- use any names and pick a file per emotion in Settings (live previews + a **Show** button that puts her on screen for 4 s).

`gif` `webp` `apng` `png` `jpg` `svg` all work; animated WebP with transparency looks best.

The emotion names are the ones in the [mood gallery](#-her-moods) above.

Sprites folder: `~/.config/femmesoul/assets` (Linux) · `~/Library/Application Support/femmesoul/assets` (macOS) · `%APPDATA%\femmesoul\assets` (Windows).

## ✝ The bar menu — settings

Tray icon → **Settings…** (or `curl -X POST 127.0.0.1:47821/settings` — bind it to a key). Everything applies instantly.

<p align="center"><img src="docs/settings.webp" alt="The settings window" width="620"></p>


| | |
|---|---|
| **Appearance** | language · size 40–300 % (her feet stay put) · opacity · screen corner (top/bottom, left/right) · *move to that corner* |
| **Claude Code** | connect / disconnect (adds or removes the hooks) · *launch together with Claude Code* |
| **Emotions** | a file per emotion, with previews |
| **Behaviour** | minimum time per emotion · how long an error lingers · done → idle · idle → sleepy |

## ✝ Sober up — uninstall

1. Settings → uncheck **Connected to Claude Code** (removes the hooks).
2. Remove the app. Script install: `rm -r ~/.local/bin/femmesoul ~/.local/share/femmesoul ~/.local/share/applications/femmesoul.desktop`. Otherwise uninstall it like any app.
3. Optionally delete the settings folder (one level above the sprites folder).

## ✝ Hyprland & friends

On Hyprland and other wlroots compositors she lives on a **layer-shell** surface: on every workspace,
never steals focus, clicks around her fall through. That needs `gtk-layer-shell` (bundled in the
release; otherwise the `libgtk-layer-shell0` / `gtk-layer-shell` package). Without it — or on
GNOME/KDE — she sits in a regular always-on-top window. `FEMMESOUL_NO_LAYER=1` forces that.

Skip the open animation on Hyprland:

```lua
hl.layer_rule({match = {namespace = "^(femmesoul)$" }, no_anim = true})
```

## ✝ Under the counter — how it works

```
Claude Code ──hook──▶ femmesoul hook ──POST 127.0.0.1:47821/event──▶ the overlay (Tauri)
```

Claude Code runs `femmesoul hook` on every event. It passes a short summary to the overlay in under
100 ms and can never break Claude — every error is swallowed. If the overlay is off when a session
starts, the hook pours her a drink and wakes her up.

Environment: `FEMMESOUL_PORT` (default `47821`) · `FEMMESOUL_ASSETS` (sprites folder) · `FEMMESOUL_NO_LAYER`.

## ✝ Brew your own — build from source

Node 20+, Rust and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS.

```sh
npm install
npm run tauri dev     # run it
npm test              # mood state machine tests
npm run tauri build   # installers → src-tauri/target/release/bundle
```

Pushing a `v*` tag builds releases for all three platforms via GitHub Actions.

## ✝ License

The **code** is MIT-licensed, see [LICENSE](LICENSE). The MIT license covers the code only: the character art in `src-tauri/sprites` belongs to Alliance Arts / WHO YOU and is not covered by it.

## ✝ Credits

- **Code or Puke / femmeSoul** — made by **[snake7071](https://github.com/snake7071)**.
- **The demon girl and her animations** — **[PUKEY GODDESS SHOT TRICK](https://store.steampowered.com/app/4150720/PUKEY_GODDESS_SHOT_TRICK/)** by **Alliance Arts** & **WHO YOU**. All rights reserved by them.

<p align="center">
  <a href="https://store.steampowered.com/app/4150720/PUKEY_GODDESS_SHOT_TRICK/"><img src="https://img.shields.io/badge/%F0%9F%A5%83_Buy_the_game-it%27s_cheaper_than_a_shot-e07aa8?style=for-the-badge&labelColor=1a0f16" alt="Buy the game"></a>
</p>

<p align="center"><sub>✝ drink responsibly · code irresponsibly ✝</sub></p>
