# SikaDive — usage and reference

The full technical guide: supported desktops, running, building, configuration, local actions,
diagnostics and development. For the overview, see the [README](../README.md).

> [!NOTE]
> SikaDive keeps Freefall's command-line name so upstream fixes merge cleanly: the program is
> `freefall` (plus `freefall-rtc` and, on Linux, `freefall-wayland`), its window class is
> `freefall-bar`, and its settings live in the `freefall` config folder.

- [Supported environments](#supported-environments)
- [Quick start](#quick-start)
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
| **Linux — GNOME** *(Wayland)* | XDG Desktop Portal `ScreenCast` + PipeWire (`restore_token`) | GNOME Shell 45–51 extension (`freefall --install-gnome-extension`) | `RemoteDesktop` + `libei` (EIS) with D-Bus fallback; Overview & workspace hotkeys | PulseAudio / PipeWire-Pulse (`pacat`) + `--system-audio` |
| **Linux — KDE Plasma** *(Wayland)* | XDG Desktop Portal `ScreenCast` + PipeWire (`restore_token`) | `wlr-layer-shell` (`xdg-output` matching + fractional scaling) | `RemoteDesktop` + `libei` (EIS) with D-Bus fallback; KRunner & KWin hotkeys | PulseAudio / PipeWire-Pulse (`pacat`) + `--system-audio` |
| **Linux — Hyprland** *(Wayland)* | `grim` (focused or `--monitors all`) | `wlr-layer-shell` + fractional scaling | `hyprctl`, `freefall-wayland`, `wtype`/`ydotool`, launcher, described `Super` shortcuts | PulseAudio / PipeWire-Pulse (`pacat`) + `--system-audio` |
| **Linux — Sway** *(Wayland)* | `grim` | `wlr-layer-shell` + fractional scaling | Compositor-scoped `freefall-wayland` + `wtype` | PulseAudio / PipeWire-Pulse (`pacat`) + `--system-audio` |
| **Linux — Niri** *(Wayland)* | `grim` (focused output) | `wlr-layer-shell` + fractional scaling | Output-scoped pointer via `freefall-wayland`, virtual keyboard, `wtype`, `niri msg` | PulseAudio / PipeWire-Pulse (`pacat`) + `--system-audio` |
| **Linux — X11** | RandR 1.5 (primary, connector or all) | X SHAPE 1.1 click-through ink and floating replies | XTest (`enigo`) | PulseAudio / PipeWire-Pulse (`pacat`) + `--system-audio` |
| **Windows** *(x86_64)* | DXGI/GDI capture (`--monitors` / `--monitors all`) | Native Win32 layered window per monitor | `enigo` (`SendInput`) | WASAPI (`cpal`) + WASAPI loopback (`--system-audio`) |
| **Android** *(on-device app, [`android/`](../android/))* | Shizuku `UserService` or Portal fallback | Two-window native overlay + draggable HUD pill | Shizuku `UiAutomation` / Portal touch and typing | Native Android WebRTC |
| **Sandbox** *(default)* | Built-in synthetic two-button desktop | Rendered into the sandbox stream | Virtual pointer, keyboard and buttons | Optional |

<details>
<summary><strong>Platform notes</strong></summary>

- **GNOME:** Mutter has no `wlr-layer-shell`. Run `freefall --install-gnome-extension` to install the
  click-through overlay, then log out and in (or `gnome-extensions enable freefall-overlay@freefall.local`).
  Without it, capture, voice and input still work.
- **GNOME & KDE portals:** the share dialog's single-use `restore_token` is saved under
  `$XDG_STATE_HOME/freefall/` (mode `0600`) so later connections skip the dialog. Granted permissions are
  respected strictly: a view-only share still shows ink, and denied input never falls back to other tools.
  Override the input path with `--portal-input dbus|eis`.
- **Niri:** needs `WAYLAND_DISPLAY`, a live `NIRI_SOCKET` and the `niri` CLI (check with `freefall --doctor`).
  Capture, ink and pointer follow the output focused at start.
- **Linux modifiers:** Skydive's `cmd` maps to `Super`; `Ctrl` stays the application shortcut key.
- **Sandbox:** `freefall` with no flags starts a real Skydive session against a synthetic two-button task
  without sharing your desktop.

</details>

---

## Quick start

### 1. Try the click-through overlay offline (no account)

```sh
freefall --mode linux --demo        # Windows: freefall.exe --mode windows --demo
```

Draws sample strokes, labels and eraser passes over your desktop without reading credentials, opening a
network connection or injecting input.

### 2. The floating control bar (`--bar`)

```sh
freefall --mode linux --bar         # Windows: freefall.exe --mode windows --bar
```

- Starts as a compact pill with **Connect** and the **Mic** toggle; the chevron expands it to the
  conversation view, toggles, **Test overlay**, **Log** and **Settings**.
- **Settings** applies live and saves to `$XDG_CONFIG_HOME/freefall/config.toml`
  (`%APPDATA%\freefall\config.toml` on Windows): UI size (100–150 %, default 130 %), theme, account,
  reasoning effort, FPS, audio devices, wake word and `@ff` actions.
- **Sign in** in the bar uses ChatGPT OAuth (browser PKCE, device-code fallback) — no terminal needed.
- Press **Esc Esc** while the bar is focused to stop the session, release held input and clear the overlay.
- Hyprland: add a window rule for class `freefall-bar` (`float`, `decorate = false`, `no_shadow`, `no_blur`).
- `--idle-timeout 180` disconnects after three idle minutes and leaves the bar ready to reconnect.

### 3. Voice and text from a terminal

```sh
freefall --mode linux --mic --interactive --timeout 300
```

Wait for `[READY]`, switch to the window you want help with, and speak or type. `/overlay off|on`,
`/clear` and `/quit` work while connected. Add `--system-audio` to share what your computer is playing,
and `--speak-labels` for local speech readback.

### 4. Optional browser control page (`--ui`)

```sh
freefall --mode linux --ui --timeout 300
```

Open the printed loopback address in Chrome or Chromium.

---

## Build from source

SikaDive does not publish packages yet; build it from this repository.

**With Docker (no toolchain on the host):**

```sh
tools/sikadive/build.sh          # format check, clippy, tests and release binaries into dist/
tools/sikadive/build.sh build    # release binaries only
```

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

Keep `freefall`, `freefall-rtc` and `freefall-wayland` together. Optional runtime tools: `pacat` for
audio, `espeak-ng` for `--speak-labels`, and `grim` / `wtype` / a launcher on Hyprland, Sway and Niri.

**Windows** — Rust (`x86_64-pc-windows-msvc`), Visual Studio C++ Build Tools, CMake, NASM and Git:

```powershell
pwsh -File scripts\prepare-deps.ps1
$env:CMAKE_POLICY_VERSION_MINIMUM = "3.5"
cargo build --release --locked --bin freefall --bin freefall-rtc
```

---

## Configuration

Defaults are read from `$XDG_CONFIG_HOME/freefall/config.toml` (`%APPDATA%\freefall\config.toml` on
Windows); `--config FILE` picks another file. Command-line flags win for the current run and are never
written back.

```toml
ui_scale = 130            # SikaDive: 100, 115, 130 or 150
bar_theme = "dark"
reasoning_effort = "low"
fps = 10.0
mic = true
overlay = true
typewriter = false
hyprland_bindings = true
monitors = "focused"
auto_connect = false
context = "Ask before closing windows."

[wake_word]
enabled = false
start_phrases = ["hey freefall"]
stop_phrases = ["stop freefall"]
threshold = 0.25
chimes = true
```

- **Multi-monitor:** `--monitors all`, `--monitors 2`, `--monitors DP-2`, or **Settings**.
  `freefall --list-displays` lists X11 connectors.
- **Hyprland shortcuts:** described `Super` binds are shared on connect; turn off with
  `--no-hyprland-bindings` or `hyprland_bindings = false`.
- **Typewriter replies** on layer-shell desktops: `--typewriter` or `typewriter = true`.
- **Preview the exact instructions** before connecting: `freefall --mode linux --print-context`.

## Hands-free wake word

Off by default. Turn it on from the **Wake** chip, in **Settings**, or with `--wake-word`. On standby the
microphone stays 100 % local; say the start phrase to connect and the stop phrase to hang up (same as
**Esc Esc**). The ~17 MB offline model is downloaded once and SHA-256 verified into
`$XDG_DATA_HOME/freefall/models/`. Tune with `--wake-phrase`, `--stop-phrase` and `--wake-threshold`.

## Named local actions (`@ff`)

Give Skydive a fixed allowlist of local commands in `config.toml` under `[actions.<name>]` (or in
**Settings → Actions**). Each name maps to an exact `argv`; extra arguments are never accepted. Output
(up to 512 bytes) is composited into the outbound video only.

> [!CAUTION]
> Actions run automatically as your user and their output is sent to Skydive. Only allowlist commands
> you trust, and keep secrets out of descriptions and output.

## Parent-directed sessions (`--planner`)

A parent Codex model sets directives for Skydive and checks the results; each parent turn uses
**additional Codex quota**. Turn it on with **Planner → Direct Skydive** in the expanded bar or `--planner`:

```sh
freefall --mode linux --interactive --timeout 1800 --planner \
  --prompt 'Review the open queue and identify the three most urgent items.'
```

`/planner pause`, `/planner resume`, `/planner status` and `/planner interval 30` control it during a
session. Settings live under `[planner]` in `config.toml`. See the
[protocol notes](protocol.md#parent-directed-sessions) for details.

---

## Diagnostics, sign-in and tracing

- `freefall --probe` / `--doctor` checks helper tools, the display session, portals, the GNOME extension
  and account endpoints without capturing the screen.
- `freefall --login` (or **Sign in** in the bar) stores tokens privately (`0600`) and refreshes them.
  Named profiles: **Settings → Account → + Add account**, or `freefall --login --account Work`.
- `--trace FILE` appends a private (`0600`) JSONL log of events and command results. See
  [protocol.md](protocol.md) for the wire protocol.

## Develop and verify

```sh
tools/sikadive/build.sh test     # fmt, clippy -D warnings and the offline unit tests, in Docker
tools/sikadive/shots.sh          # README screenshots and demo video from a private headless desktop
```

With the Nix shell: `direnv exec . just check`, `just test-headless`, `just test-ui`, `just test-audio`.
`just test-live` starts metered Skydive sessions.
