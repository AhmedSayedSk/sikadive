# SikaDive — usage and reference

The full technical guide: supported desktops, running, building, configuration, local actions,
diagnostics and development. For the overview, see the [README](../README.md).

> [!NOTE]
> **The command is `sikadive`.** With no arguments it opens the SikaDive window, and it works on this
> computer's system (Linux or Windows) without `--mode`. An explicit
> `--mode sandbox|android|linux|windows` is still respected. `sikadive --version` prints
> `sikadive 0.11.1`.
>
> Under the hood, `sikadive` is the engine file `freefall` under its own name. The engine files keep
> Freefall's names so upstream fixes merge cleanly: `freefall`, `freefall-rtc` and (on Linux)
> `freefall-wayland` must stay in the same folder as `sikadive`. Also unchanged: the settings and state
> folders are named `freefall`, the window class is `freefall-bar`, the GNOME extension is
> `freefall-overlay@freefall.local`. The wake phrases are SikaDive's own: "hey sikadive" / "stop sikadive".
> Started as `freefall`, the program behaves exactly as Freefall does (it needs `--mode linux --bar`
> and so on).

- [Supported environments](#supported-environments)
- [Quick start](#quick-start)
- [The SikaDive window](#the-sikadive-window)
- [Build from source](#build-from-source)
- [Configuration](#configuration)
- [Hands-free wake word](#hands-free-wake-word)
- [Named local actions (`@ff`)](#named-local-actions-ff)
- [Parent-directed sessions (`--planner`)](#parent-directed-sessions---planner)
- [Diagnostics, sign-in and tracing](#diagnostics-sign-in-and-tracing)
- [Develop and verify](#develop-and-verify)

---

## Supported environments

| Environment | Screen capture | Click-through ink overlay | Input & hotkeys | Audio (`--mic` / playback) |
|---|---|---|---|---|
| **Linux — GNOME** *(Wayland)* | XDG Desktop Portal `ScreenCast` + PipeWire (`restore_token`) | GNOME Shell 45–51 extension (`sikadive --install-gnome-extension`) | `RemoteDesktop` + `libei` (EIS) with D-Bus fallback; Overview & workspace hotkeys | PulseAudio / PipeWire-Pulse (`pacat`) + `--system-audio` |
| **Linux — KDE Plasma** *(Wayland)* | XDG Desktop Portal `ScreenCast` + PipeWire (`restore_token`) | `wlr-layer-shell` (`xdg-output` matching + fractional scaling) | `RemoteDesktop` + `libei` (EIS) with D-Bus fallback; KRunner & KWin hotkeys | PulseAudio / PipeWire-Pulse (`pacat`) + `--system-audio` |
| **Linux — Hyprland** *(Wayland)* | `grim` (focused or `--monitors all`) | `wlr-layer-shell` + fractional scaling | `hyprctl`, `freefall-wayland`, `wtype`/`ydotool`, launcher, described `Super` shortcuts | PulseAudio / PipeWire-Pulse (`pacat`) + `--system-audio` |
| **Linux — Sway** *(Wayland)* | `grim` | `wlr-layer-shell` + fractional scaling | Compositor-scoped `freefall-wayland` + `wtype` | PulseAudio / PipeWire-Pulse (`pacat`) + `--system-audio` |
| **Linux — Niri** *(Wayland)* | `grim` (focused output) | `wlr-layer-shell` + fractional scaling | Output-scoped pointer via `freefall-wayland`, virtual keyboard, `wtype`, `niri msg` | PulseAudio / PipeWire-Pulse (`pacat`) + `--system-audio` |
| **Linux — X11** | RandR 1.5 (primary, connector or all) | X SHAPE 1.1 click-through ink and floating replies | XTest (`enigo`) | PulseAudio / PipeWire-Pulse (`pacat`) + `--system-audio` |
| **Windows** *(x86_64)* | DXGI/GDI capture (`--monitors` / `--monitors all`) | Native Win32 layered window per monitor | `enigo` (`SendInput`) | WASAPI (`cpal`) + WASAPI loopback (`--system-audio`) |
| **Android** *(on-device app, [`android/`](../android/))* | Shizuku `UserService` or Portal fallback | Two-window native overlay + draggable HUD pill | Shizuku `UiAutomation` / Portal touch and typing | Native Android WebRTC |
| **Sandbox** *(`--mode sandbox`)* | Built-in synthetic two-button desktop | Rendered into the sandbox stream | Virtual pointer, keyboard and buttons | Optional |

<details>
<summary><strong>Platform notes</strong></summary>

- **GNOME:** Mutter has no `wlr-layer-shell`. Run `sikadive --install-gnome-extension` to install the
  click-through overlay, then log out and in (or `gnome-extensions enable freefall-overlay@freefall.local`).
  Without it, capture, voice and input still work.
- **GNOME & KDE portals:** the share dialog's single-use `restore_token` is saved under
  `$XDG_STATE_HOME/freefall/` (mode `0600`) so later connections skip the dialog. Granted permissions are
  respected strictly: a view-only share still shows ink, and denied input never falls back to other tools.
  Override the input path with `--portal-input dbus|eis`.
- **Niri:** needs `WAYLAND_DISPLAY`, a live `NIRI_SOCKET` and the `niri` CLI (check with `sikadive --doctor`).
  Capture, ink and pointer follow the output focused at start.
- **Linux modifiers:** Skydive's `cmd` maps to `Super`; `Ctrl` stays the application shortcut key.
- **Sandbox:** `sikadive --mode sandbox` starts a real Skydive session against a synthetic two-button
  task without sharing your desktop.

</details>

---

## Quick start

The examples use the `sikadive` command. After a Docker build it is `dist/sikadive`.

> [!TIP]
> **Windows:** the program file is `freefall.exe`. Double-click it to open the window (from a terminal:
> `freefall.exe --mode windows --bar`), and add `--mode windows` to the other commands below, for
> example `freefall.exe --mode windows --demo`. A copy of it named `sikadive.exe` takes the same short
> commands as on Linux.

### 1. Try the click-through overlay offline (no account)

```sh
sikadive --demo
```

Draws sample strokes, labels and eraser passes over your desktop without reading credentials, opening a
network connection or injecting input.

### 2. Open the SikaDive window

```sh
sikadive
```

- The first run opens the full window on **Ask**. Press **Sign in** — it uses ChatGPT OAuth (browser
  PKCE, device-code fallback), so no terminal is needed — then **Connect**, and pick what to share in
  your desktop's own dialog.
- Ask out loud, or type a question and press Enter. If you are not connected yet, Enter connects and
  sends it.
- Press **Esc Esc** while the window is focused to stop the session, release held input and clear the
  overlay.
- Settings save by themselves to `$XDG_CONFIG_HOME/freefall/config.toml`
  (`%APPDATA%\freefall\config.toml` on Windows).
- To open the window together with other options, add `--bar`: `sikadive --bar --idle-timeout 180`
  disconnects after three idle minutes and leaves the window ready to reconnect.
- Hyprland: add a window rule for class `freefall-bar` (`float`, `decorate = false`, `no_shadow`, `no_blur`).

Every part of the window is described in [The SikaDive window](#the-sikadive-window).

### 3. Voice and text from a terminal

```sh
sikadive --mic --interactive --timeout 300
```

Wait for `[READY]`, switch to the window you want help with, and speak or type. `/overlay off|on`,
`/clear` and `/quit` work while connected. Add `--system-audio` to share what your computer is playing,
and `--speak-labels` for local speech readback.

### 4. Optional browser control page (`--ui`)

```sh
sikadive --ui --timeout 300
```

Open the printed loopback address in Chrome or Chromium.

---

## The SikaDive window

A small app with a sidebar. You can drag it from any empty space. It reopens the way you left it — as
the full window or as the compact pill — and the first run opens the full window. The full window
keeps one size in every section; a section with more in it than fits scrolls inside the window.

<img src="images/sikadive-bar.webp" width="760" alt="The SikaDive window on Ask, signed out: a dark rail of colour tiles for the five sections, with shrink and close at its foot; a yellow tile with the status and the next step in a bold heading; a dark tile with usage, the Sign in button and the microphone; three colour tiles with questions to try; and one bar with the question box, three dots that open into the session's switches, and Send.">

- **On the left (the rail):** the logo and one colour tile per section — rest the pointer on a tile to
  read its name — and, at the foot, shrink-to-pill and close.
- **At the top of Ask:** a big tile that tells you the next step — yellow when ready, blue while
  connecting, mint while live — with the status (**Ready**, **Connecting…** or **Live**). Beside it,
  the dark tile with your usage, the one main button — **Sign in**, **Connect** or **Stop**, whichever
  is the next step (**Cancel** while it is connecting) — and the microphone button.
- **At the top of the other sections:** the title with one line of guidance, and the status badge and
  the microphone button on the right.
- A confirmation request or the sign-in panel shows in whichever section you are in.

| Section | What is in it |
|---|---|
| **Ask** | Kept to what a first-time user needs. Three colour tiles offer questions to try ("What am I looking at?", "Explain this error", "Show me where to click"); once you have asked something they give way to the conversation, as chat bubbles. Below, one bar: the question box, three dots, and **Send**. Rest the pointer on the dots and they slide open into the switches **Draw on screen**, **Share audio** and **Wake word**, and **Clear drawings** (and, while a session is drawing, the hide/show eye); they fold again when the pointer leaves. |
| **Activity** | The session log: everything that happened in this session. |
| **Settings** | Everyday options in plain language, then **Advanced settings** — see [Settings](#settings). Advanced opens with **This session**: the option chips **Draw on screen**, **Share audio** and **Wake word**, and two panes — **Instructions** (notes and rules for this session only) and **Planner**. |
| **Account** | Your ChatGPT sign-in and saved accounts. |
| **Help** | Staying in control (Esc twice stops everything), what is shared, letting the AI click and type, internet use, **Test drawings**, **Run checks**, and links to this guide and the issue tracker. |

**The compact pill.** The shrink button turns the window into a small pill with a short question box,
the microphone button and the main button. Its arrow opens the full window again.

<img src="images/sikadive-help.webp" width="760" alt="The Help section: Stop everything with Esc Esc, What is shared, Let the AI click and type, Internet use, then Test drawings and Run checks buttons and links to the user guide and issue tracker.">

### Settings

Each row has a name, one line that explains it, and its control. Changes save by themselves.

| Group | Options |
|---|---|
| **Appearance** | **Text size** (100, 115, 130 or 150 %) · **Theme** (Light or Dark) |
| **Voice** | **Microphone on at start** · **Wake word** · **Speak replies aloud** |
| **Screen and control** | **Draw answers on screen** · **Answers stay on screen** (Auto, Until next, Always) · **Connect when SikaDive opens** · **Keep running in the tray** |

**Advanced settings** opens the expert options in tabs: **General**, **Audio**, **Wake word**,
**Actions**, **Planner** and **Checks**. It repeats nothing from the groups above, and it shows only the
rows that apply to your desktop. **General** holds, among others, **Thinking effort** and **Screen
updates** (how many pictures of your screen are sent each second).

<img src="images/sikadive-advanced.webp" width="760" alt="Settings with Advanced settings open: the three plain-language groups, then a card with the tabs General, Audio, Wake word, Actions, Planner and Checks, showing the config file location, floating replies, session options and thinking effort.">

### Answers on screen

Freefall leaves a drawn answer in place until the AI erases it, so in a long spoken conversation old
answers pile up. SikaDive tidies the screen by itself:

- **A new answer replaces the one before it.** The first drawing that arrives after you have spoken or
  typed again (and at least 2 seconds after the previous drawing), or after 8 quiet seconds, clears
  what was there first.
- **A finished answer can leave by itself** (Auto only) after a reading time: 10 seconds plus 0.09 seconds for each
  character of text — never less than 15 seconds, never more than 90. A 100-character answer stays
  19 seconds. The time counts from the AI's last action, so the answer waits while the AI is still
  working. It also stays at least 8 seconds after you last spoke or typed.
- **The small status note** (for example "Opening Settings…") clears 8 seconds after the AI goes idle.

Choose how this works in **Settings → Screen and control → Answers stay on screen**:

| In Settings | In `config.toml` | What happens |
|---|---|---|
| **Until next** (default) | `answers = "next_answer"` | An answer stays until the next one replaces it. It is never timed out, so the AI can still see its last answer when you ask a follow-up. |
| **Auto** | `answers = "auto"` | All of the above: a finished answer also clears itself. The AI reads the screen, so after an answer has cleared it may ask you to repeat what a follow-up refers to. |
| **Always** | `answers = "keep"` | Nothing is removed automatically — only the AI or **Clear drawings** erases. |

The SikaDive window uses Until next unless you choose otherwise. The other command-line modes
(`--interactive`, `--ui`) keep answers, as Freefall does, unless `answers` is set in `config.toml`.

### How long the AI remembers inside one session

The service's memory is counted in pictures of your screen, not in minutes or sentences: every
picture it receives pushes an older part of the conversation out. In scripted tests at Freefall's 10
pictures a second, a fact was forgotten after about 40 seconds; at 1 a second it was still there after
two minutes. SikaDive therefore:

- does not send a screen that has not changed (one refresh every 5 seconds instead), so talking over a
  still screen costs almost no memory;
- sends at most **3 pictures a second** while the screen changes (Settings → Advanced → General →
  **Screen updates**, or `fps` in `config.toml`). Lower gives a longer memory; higher lets the AI
  follow fast movement more closely;
- tells the AI that the session is one conversation, and uses the "medium" thinking effort by default.

A screen that never stops moving (a playing video, a long run of clicks) still uses the memory up, so
on a long task repeat the goal when you correct it. Planner sessions keep the steady stream. A long
job that Claude hands over is kept for you, whatever the screen does: see
[Tasks from Claude](#tasks-from-claude-sikadive-mcp).

### What a new connection remembers

The service keeps a conversation only for as long as one connection lasts. After **Stop**, a dropped
link or the service's own idle timeout, the next connection would start from nothing. SikaDive
therefore adds a recap to the instructions of every new connection: the last 8 turns from the session
log (typed questions and the answers, each cut to 320 characters). Spoken questions are not
transcribed on your computer, so they are not in it. **Clear log** in Activity empties the recap.

To see exactly what the service sent when something goes wrong, start with
`sikadive --bar --trace /path/outside/the/project/trace.jsonl`. A trace can contain what you said
and what was on screen, so keep it private.

### The usage card

The dark tile at the top right of Ask, above the main button, shows two things:

- **Codex** — the share of your ChatGPT plan's Codex quota that is used, with a bar. The row names
  the period the figure covers when the service reports it — "Codex · 5-hour", "Codex · weekly" — and
  a second, longer limit gets a row of its own. Rest the pointer on the tile to see when each period
  starts again.
- **Internet** — the total data of the current or last session, with "Sending X Mbps" while a session
  is live. Hover over the card to see how much was sent and received, and the current upload and
  download speed.

The internet numbers come from the connection's own byte counters (WebRTC), reported once a second.
Nothing is sent until you connect. A session uploads your screen as video at up to about 3 Mbps while
the picture changes; a lower **Screen updates** value in **Advanced settings → General** uses less.

---

## Build from source

SikaDive does not publish packages yet; build it from this repository.

**With Docker (no toolchain on the host):**

```sh
tools/sikadive/build.sh          # format check, clippy, tests and release binaries into dist/
tools/sikadive/build.sh build    # release binaries only
```

Both leave `dist/sikadive` — the command you run — beside the engine files `freefall`, `freefall-rtc`
and `freefall-wayland`.

**Natively** — stable Rust 1.85+, `curl`, `tar`, `patch`, and the OpenH264 / Opus build headers:

- Debian / Ubuntu:
  ```sh
  sudo apt-get install -y build-essential nasm pkg-config libclang-dev libopus-dev libpipewire-0.3-dev \
    libwayland-dev libxkbcommon-dev libxcb1-dev libegl-dev libgbm-dev libdrm-dev \
    libgl-dev libx11-dev libxcursor-dev libxi-dev libxrandr-dev
  ```
- Fedora:
  ```sh
  sudo dnf install -y gcc gcc-c++ nasm pkgconf-pkg-config clang-devel opus-devel pipewire-devel \
    wayland-devel libxkbcommon-devel libxcb-devel libglvnd-devel mesa-libgbm-devel libdrm-devel \
    libX11-devel libXcursor-devel libXi-devel libXrandr-devel
  ```
- Arch:
  ```sh
  sudo pacman -S --needed base-devel nasm pkgconf clang opus libpipewire wayland libxkbcommon \
    libxcb libglvnd mesa libdrm libx11 libxcursor libxi libxrandr
  ```

```sh
./scripts/prepare-deps.sh && cargo build --release --locked --bins
```

A native build names the program `freefall`. To get the `sikadive` command, add a link beside it:

```sh
ln -s freefall target/release/sikadive
```

Keep `sikadive`, `freefall`, `freefall-rtc` and `freefall-wayland` together in one folder. Optional
runtime tools: `pacat` for audio, `espeak-ng` for `--speak-labels`, and `grim` / `wtype` / a launcher on
Hyprland, Sway and Niri.

**Windows** — Rust (`x86_64-pc-windows-msvc`), Visual Studio C++ Build Tools, CMake, NASM and Git:

```powershell
pwsh -File scripts\prepare-deps.ps1
$env:CMAKE_POLICY_VERSION_MINIMUM = "3.5"
cargo build --release --locked --bin freefall --bin freefall-rtc
```

This gives `freefall.exe` and `freefall-rtc.exe`; keep them together. Copy `freefall.exe` to
`sikadive.exe` beside them if you want the short `sikadive` commands.

---

## Configuration

Defaults are read from `$XDG_CONFIG_HOME/freefall/config.toml` (`%APPDATA%\freefall\config.toml` on
Windows); `--config FILE` picks another file. Command-line flags win for the current run and are never
written back.

```toml
ui_scale = 130            # SikaDive: 100, 115, 130 or 150
bar_theme = "dark"
reasoning_effort = "medium"
fps = 3.0
mic = true
overlay = true
answers = "next_answer"   # SikaDive: "next_answer" (default), "auto" or "keep"
typewriter = false
hyprland_bindings = true
monitors = "focused"
auto_connect = false
context = "Ask before closing windows."

[wake_word]
enabled = false
start_phrases = ["hey sikadive"]
stop_phrases = ["stop sikadive"]
threshold = 0.25
chimes = true
```

- **Answers on screen:** `answers` decides when a drawn answer is removed again — `"auto"` (a new
  answer replaces the last one, and a finished answer clears itself), `"next_answer"` (replaced by the
  next answer, never timed out) or `"keep"` (nothing is removed automatically). See
  [Answers on screen](#answers-on-screen).
- **Multi-monitor:** `--monitors all`, `--monitors 2`, `--monitors DP-2`, or **Settings**.
  `sikadive --list-displays` lists X11 connectors.
- **Hyprland shortcuts:** described `Super` binds are shared on connect; turn off with
  `--no-hyprland-bindings` or `hyprland_bindings = false`.
- **Typewriter replies** on layer-shell desktops: `--typewriter` or `typewriter = true`.
- **Preview the exact instructions** before connecting: `sikadive --print-context`.

## Hands-free wake word

Off by default. Turn it on with the **Wake word** chip in **Ask**, in **Settings → Voice**, or with
`--wake-word`. On standby the microphone stays 100 % local; say the start phrase to connect and the stop
phrase to hang up (same as **Esc Esc**). The default phrases are "hey sikadive" and "stop sikadive".
SikaDive is not an English word, so the recogniser also accepts how it sounds — "sika dive", "seeka
dive", "seek a dive". If it does not hear you well, add your own spelling, or any other phrase, in
**Settings → Advanced settings → Wake word**, or with `--wake-phrase` and `--stop-phrase`
(`--wake-threshold` tunes the sensitivity). A `config.toml` that still names "hey freefall" keeps working. The ~17 MB offline model is downloaded
once and SHA-256 verified into `$XDG_DATA_HOME/freefall/models/`.

## Named local actions (`@ff`)

Give Skydive a fixed allowlist of local commands in `config.toml` under `[actions.<name>]` (or in
**Settings → Advanced settings → Actions**). Each name maps to an exact `argv`; extra arguments are never
accepted. Output (up to 512 bytes) is composited into the outbound video only.

> [!CAUTION]
> Actions run automatically as your user and their output is sent to Skydive. Only allowlist commands
> you trust, and keep secrets out of descriptions and output.

## Parent-directed sessions (`--planner`)

A parent Codex model sets directives for Skydive and checks the results; each parent turn uses
**additional Codex quota**. Turn it on with **Planner → Direct Skydive** under **Ask**, or with `--planner`:

```sh
sikadive --interactive --timeout 1800 --planner \
  --prompt 'Review the open queue and identify the three most urgent items.'
```

`/planner pause`, `/planner resume`, `/planner status` and `/planner interval 30` control it during a
session. Settings live under `[planner]` in `config.toml`. See the
[protocol notes](protocol.md#parent-directed-sessions) for details.

---

## Tasks from Claude (`sikadive mcp`)

> **Experimental.** The whole path is covered by offline tests; it has not yet been run against the
> live service. The wording of the task messages and the picture counts will be tuned from live runs.

Claude — in Claude Code, Claude Desktop or any other [MCP](https://modelcontextprotocol.io) client —
can give SikaDive a hands-on job on this computer's screen and stay with it until it is finished:
*test the sign-up form and tell me what breaks*, *open the app's settings and collect the test
configuration*. Claude has the long memory and writes the plan; SikaDive has the eyes and the hands.

```sh
claude mcp add --scope user sikadive -- sikadive mcp     # once, to add it to Claude Code
```

### Why a task does not get lost

The screen model's memory is short and counted in pictures
([see above](#how-long-the-ai-remembers-inside-one-session)), so a long job would lose its own goal.
A task from Claude is therefore *kept*, the way a long conversation is compacted and continued:

1. **State.** The task is typed to the model: the goal and anything already known.
2. **Work.** The model works step by step and reports in short lines. `FACT: name = value` records
   a value it was asked to find, `DONE: …` ends the task, `BLOCKED: …` hands it back to Claude.
3. **Compact and continue.** After 150 pictures, at the next quiet moment — or after 210 at the
   latest — the task is stated again with everything known, and the model is asked for one
   `SUMMARY: …` line. That summary takes the place of the progress lines it covers, so the task's
   memory stays small however long the work runs. Then back to step 2.
4. The same happens when the model says it has lost the task (it writes `TASK?` instead of asking
   you), and when the work stalls. After three reminders without movement, Claude is asked.

If the session itself ends — its time ran out, the link dropped, the app was restarted — the task is
marked *interrupted*, and `sikadive_continue` carries it on in a new session from where it stood.

### Every task has a folder on your computer

`~/.local/state/freefall/tasks/<task id>/` (set `SIKADIVE_TASKS_DIR` to keep them elsewhere):

| File | What it holds |
| --- | --- |
| `memory.json` | The goal, the state, the result, the rolling summary, the **facts** collected (name and value — for example the configuration values a test needs), the progress lines since the summary, and counters. Rewritten whenever something changes. |
| `log.jsonl` | One line per event with its time, only ever added to: each time the task was stated (with the full text), every report, step, fact, summary, message from Claude and change of state. |

Both are private to your user account. A fact whose name looks like a secret — password, token,
API key, card number — is not written down: the file and Claude get "(not recorded)" instead.

### The tools Claude gets

| Tool | What it does |
| --- | --- |
| `sikadive_start_task` | Gives the task: a `goal`, optional `notes` (already done or known), `minutes` (15 by default, 120 at most) and `screen` — `desktop`, or `sandbox` for a practice screen that touches nothing. Opens a session if none is open. |
| `sikadive_task_status` | State, result, summary, facts, what happened since the last call, and what to do next. `wait_seconds` (up to 120) waits for news. |
| `sikadive_tell` | Types a message to the model: an answer, a correction, the next instruction. |
| `sikadive_continue` | Carries the same task on: stated again in the open session, or resumed from its folder in a new one. Takes a `note`, a `fact`, or Claude's own `summary`. |
| `sikadive_confirm` | Answers a confirmation the model asks for before an action that matters. Claude is told to ask you first. |
| `sikadive_stop` | Stops the task; with `end_session` it also closes the session. |
| `sikadive_tasks` | Lists the saved tasks, or shows one task's memory and the end of its log. |

### What to know before you use it

- **It is your real screen.** On `desktop` the model sees what you see and uses your mouse and
  keyboard. What it may see and control is still decided in your desktop's own share dialog.
- **It uses your ChatGPT allowance** while a session is open. A session with no task at work closes
  by itself three minutes after Claude's last call.
- **The microphone is off** in these sessions: the task comes from Claude, not from the room.
- **What reaches Claude:** the model's short report lines, the facts, the summary and the state. No
  picture of your screen is passed on.
- One session at a time. A second task replaces the first; the first is saved as stopped.

The same link works from a terminal, without MCP: `sikadive --mode linux --interactive --task-link`
reads `/task start {"goal":"…"}`, `/task status`, `/task tell {"text":"…"}`,
`/task continue`, `/task remember {"fact":"name = value"}` and `/task stop` on standard input, and
prints one `[TASK] {…}` line for every event.

---

## Diagnostics, sign-in and tracing

- `sikadive --doctor` (or `--probe`, or **Help → Run checks** in the window) checks helper tools, the
  display session, portals, the GNOME extension and account endpoints without capturing the screen.
- `sikadive --login` (or **Sign in** in the window) stores tokens privately (`0600`) and refreshes them.
  Named profiles: **Account → + Add account**, or `sikadive --login --account Work`.
- `--trace FILE` appends a private (`0600`) JSONL log of events and command results. See
  [protocol.md](protocol.md) for the wire protocol.

## Develop and verify

```sh
tools/sikadive/build.sh test     # fmt, clippy -D warnings and the offline unit tests, in Docker
tools/sikadive/shots.sh          # screenshots and the ink demo video from a private headless desktop
```

`shots.sh` regenerates every screenshot in a private headless desktop: it needs no account and sends
nothing. It opens the window in a known state with these switches, which also help with automation:

| Variable | Values | Effect |
|---|---|---|
| `SIKADIVE_BAR_EXPANDED` | `1` · `0` | Open as the full window (`1`) or the compact pill (`0`), whatever was remembered. |
| `SIKADIVE_BAR_SECTION` | `ask` · `activity` · `settings` · `account` · `help` | Open on this section. |
| `SIKADIVE_BAR_PANE` | `advanced` · `audio` · `wake` · `actions` · `checks` · `instructions` · `planner` | Also open one part: **Advanced settings** (`advanced`, or one of its tabs — use with the `settings` section), or the **Instructions** or **Planner** pane under **Advanced settings → This session**. |

```sh
SIKADIVE_BAR_EXPANDED=1 SIKADIVE_BAR_SECTION=settings SIKADIVE_BAR_PANE=advanced sikadive
```

With the Nix shell: `direnv exec . just check`, `just test-headless`, `just test-ui`, `just test-audio`.
`just test-live` starts metered Skydive sessions.
