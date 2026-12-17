<div align="center">

<a href="https://sikasio.com"><img src="docs/images/sikadive-banner.png" width="640" alt="SikaDive — the AI that sees your screen and draws the answer"></a>

### Open-source desktop AI screen assistant for OpenAI Skydive — Linux & Windows

[![Website](https://img.shields.io/badge/website-sikasio.com-00e0bd.svg)](https://sikasio.com)
[![License: MIT](https://img.shields.io/badge/license-MIT-067a68.svg)](LICENSE)
[![Platforms](https://img.shields.io/badge/platform-Linux%20%7C%20Windows-04342c.svg)](docs/USAGE.md#supported-environments)
[![Rust](https://img.shields.io/badge/built%20with-Rust-111113.svg)](Cargo.toml)

**[Features](#features)** · **[Screenshots](#screenshots)** · **[Get started](#get-started)** · **[Privacy](#privacy-and-safety)** · **[FAQ](#faq)** · **[Full guide](docs/USAGE.md)**

</div>

## What is SikaDive?

**SikaDive is a free, open-source desktop app that lets an AI see the window you choose and answer right on
top of it.** Ask by voice or text. SikaDive streams that window to OpenAI Skydive and draws the answer —
arrows, boxes, underlines and notes — over the app you are using. The drawings are click-through, so you
keep working underneath them, and when you allow it the AI can click, scroll and type for you.

It runs on Linux (GNOME, KDE Plasma, Hyprland, Sway, Niri, X11) and Windows, signs in with your own
ChatGPT / Codex account, and is made by [Sikasio](https://sikasio.com).

<div align="center">

<img src="docs/images/sikadive-ink-demo.webp" width="820" alt="SikaDive drawing arrows, boxes and labels over a code editor on a click-through overlay, then erasing and clearing them.">

<sub>The offline demo (<code>--demo</code>): click-through ink over a real editor — no account, no network.
<a href="docs/media/sikadive-ink-demo.mp4">MP4</a></sub>

</div>

## Features

| | |
|---|---|
| 🎙️ **Ask by voice or text** | Talk naturally or type in the bar. Answers come back as speech, text and drawings. |
| ✍️ **Answers drawn on your screen** | Arrows, boxes, underlines and labels over any app — and you can click straight through them. |
| 💬 **Conversation view** | Your questions and the AI's replies as chat bubbles in the bar, not buried in a log. |
| 🖱️ **Hands-on help, when you allow it** | The AI can click, scroll and type for you. **Esc Esc** stops everything at once. |
| 🔤 **Big, readable control bar** | 130 % UI size by default, 100–150 % in Settings, with the Sikasio dark theme. |
| 🟢 **Always know the state** | A live status chip (Ready · Connecting · Live) and a Codex usage meter in the bar. |
| 🔒 **Private by design** | Nothing is sent until you connect, and only the window you pick in the system share dialog. |
| 👂 **Offline wake word** | Optional hands-free start and stop, recognised on your computer. |
| 🧩 **Your own shortcuts** | Allowlisted local commands (`@ff`) the AI may run and read back. |
| 🖥️ **Multi-monitor, many desktops** | GNOME, KDE Plasma, Hyprland, Sway, Niri, X11 and Windows 10/11. |

## Screenshots

<div align="center">

<img src="docs/images/sikadive-bar.webp" width="820" alt="The expanded SikaDive control bar: status chip, conversation area, prompt box, display picker, audio and overlay toggles and settings links.">

<sub><strong>The control bar</strong> — status, conversation, prompt, display picker and one-click toggles.</sub>

<br><br>

<img src="docs/images/sikadive-pill.webp" width="520" alt="The collapsed SikaDive pill with prompt, microphone and sign-in buttons.">

<sub><strong>The compact pill</strong> — stays out of your way until you need it.</sub>

<br><br>

<img src="docs/images/sikadive-ink.webp" width="820" alt="Click-through ink over a code editor: an orange arrow, a cyan box and a green underline with labels.">

<sub><strong>Click-through ink</strong> — the drawings never block the app underneath.</sub>

</div>

## Get started

SikaDive is built from source for now (packages are on the [roadmap](GOAL.md)).

```sh
git clone https://github.com/AhmedSayedSk/sikadive && cd sikadive
tools/sikadive/build.sh build          # builds in Docker; binaries land in dist/
```

Then:

```sh
dist/freefall --mode linux --demo      # 1. try the click-through ink offline — no account needed
dist/freefall --mode linux --bar       # 2. open the SikaDive bar, press Sign in, then Connect
```

On GNOME, run `dist/freefall --install-gnome-extension` once for the drawing overlay, then log out and in.
Windows, native builds, configuration, wake word, local actions and diagnostics are in the
**[full guide](docs/USAGE.md)**.

> [!NOTE]
> The program keeps Freefall's command name, `freefall`, so upstream fixes keep merging cleanly.

## Privacy and safety

- **Nothing leaves your computer until you press Connect.** The offline demo makes no network connection.
- **You choose what is shared** — one window or screen, in your desktop's own share dialog.
- **Remote control is opt-in** in the same dialog, and **Esc Esc** stops the session and releases all input.
- **Your sign-in token** goes only to OpenAI's sign-in and ChatGPT servers.
- Close windows with private data before you connect: everything visible in the shared window is sent.

> [!IMPORTANT]
> SikaDive is unofficial and not made or endorsed by OpenAI. Skydive is an OpenAI service; live sessions
> use your ChatGPT account's quota.

## Roadmap

Arabic and right-to-left text, an "always hide" list for private apps, safer defaults, a redesigned
settings panel and installable packages. Progress is tracked in [GOAL.md](GOAL.md).

## FAQ

### What is SikaDive?
SikaDive is a free, open-source (MIT) desktop client for OpenAI Skydive, made by Sikasio. It lets an AI
assistant see the window you share, answer by voice or text, draw click-through annotations over your apps,
and optionally click and type for you on Linux and Windows.

### What is OpenAI Skydive?
Skydive is an OpenAI service that watches a shared screen in real time and replies with speech, text,
on-screen ink and computer actions. It is reached with a ChatGPT / Codex account that has access to it.
SikaDive is one way to use it from a Linux or Windows desktop.

### Is SikaDive official or made by OpenAI?
No. SikaDive is an independent, unofficial open-source project. It talks to an undocumented service, so a
change on OpenAI's side can break it until it is updated.

### Which desktops does SikaDive support?
Linux on GNOME, KDE Plasma, Hyprland, Sway, Niri and X11, and Windows 10/11. See
[Supported environments](docs/USAGE.md#supported-environments).

### What does SikaDive send to OpenAI?
Only during a live session: the video of the screen or window you chose in the system share dialog, your
microphone audio if it is on, and your typed prompts. Your sign-in token goes only to `auth.openai.com`
and `chatgpt.com`.

### Can the AI control my mouse and keyboard?
Only if you allow remote control in the system dialog when you connect. Press **Esc Esc** at any time to
stop the session and release all held input immediately.

### Does SikaDive cost money?
SikaDive itself is free. Skydive sessions use the quota of your own ChatGPT / Codex plan; the bar shows how
much of it is used.

### How is SikaDive related to Freefall?
SikaDive started as a fork of [Freefall](https://github.com/colonelpanic8/freefall) by Ivan Malison and
keeps its protocol and platform code. SikaDive adds its own control bar design, conversation view, status
chip, usage meter, larger UI and branding, and merges upstream fixes regularly.

### Who makes SikaDive?
[Sikasio](https://sikasio.com) — source at
[github.com/AhmedSayedSk/sikadive](https://github.com/AhmedSayedSk/sikadive). Issues and pull requests are
welcome.

## Credits and licence

SikaDive is © 2026 Sikasio and released under the [MIT licence](LICENSE). It is built on
[Freefall](https://github.com/colonelpanic8/freefall), © 2026 Ivan Malison, also MIT — thank you.
Skydive, ChatGPT and Codex are OpenAI services; SikaDive is not affiliated with OpenAI.
