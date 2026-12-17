<div align="center">

<a href="https://sikasio.com"><img src="docs/images/sikadive-banner.png" width="640" alt="SikaDive — the AI that sees your screen and draws the answer"></a>

### Open-source desktop AI screen assistant for OpenAI Skydive — Linux & Windows

[![Website](https://img.shields.io/badge/website-sikasio.com-00e0bd.svg)](https://sikasio.com)
[![License: MIT](https://img.shields.io/badge/license-MIT-067a68.svg)](LICENSE)
[![Platforms](https://img.shields.io/badge/platform-Linux%20%7C%20Windows-04342c.svg)](docs/USAGE.md#supported-environments)
[![Rust](https://img.shields.io/badge/built%20with-Rust-111113.svg)](Cargo.toml)

**[Long memory](#long-memory-the-ai-keeps-hold-of-your-task)** · **[Features](#features)** · **[How it works](#how-it-works)** · **[Screenshots](#screenshots)** · **[Get started](#get-started)** · **[Privacy](#privacy-and-safety)** · **[FAQ](#faq)** · **[Full guide](docs/USAGE.md)** · **[Contact](#maintainer)**

</div>

## What is SikaDive?

**SikaDive is a free, open-source desktop app that lets an AI see the window you choose and answer right on
top of it.** Ask by voice or text. SikaDive streams that window to OpenAI Skydive and draws the answer —
arrows, boxes, underlines and notes — over the app you are using. The drawings are click-through, so you
keep working underneath them, and when you allow it the AI can click, scroll and type for you. And it
**keeps hold of your task through a long conversation**, where other clients make the AI forget after a
few sentences — see [Long memory](#long-memory-the-ai-keeps-hold-of-your-task).

It runs on Linux (GNOME, KDE Plasma, Hyprland, Sway, Niri, X11) and Windows, signs in with your own
ChatGPT / Codex account, and is made by [Sikasio](https://sikasio.com).

<div align="center">

<img src="docs/images/sikadive-ink-demo.webp" width="820" alt="SikaDive drawing arrows, boxes and labels over a code editor on a click-through overlay, then erasing and clearing them.">

<sub>The offline demo (<code>--demo</code>): click-through ink over a real editor — no account, no network.
<a href="docs/media/sikadive-ink-demo.mp4">MP4</a></sub>

</div>

## Long memory: the AI keeps hold of your task

**The headline feature of SikaDive.** With a plain Skydive client the AI forgets what you asked after a
few sentences and replies "what should I continue?". We measured why: the service's memory is counted in
**pictures of your screen**, not in minutes or sentences. Every picture it receives pushes an older part
of the conversation out — and a client that sends 10 pictures a second fills that memory in well under a
minute.

SikaDive sends a picture only when it has something new to show:

- **An unchanged screen is not sent again** (one refresh every 5 seconds). Talking over a still screen
  costs almost no memory.
- **At most 3 pictures a second while the screen changes**, instead of 10. You can lower it further for
  an even longer memory.
- **The AI is told the session is one conversation**: a new sentence adds to the task, "continue" means
  the task in hand, and it should not ask you to repeat yourself.

| The same test: give the AI a code word, wait, then ask for it | Result |
|---|---|
| 10 pictures a second, asked after about 40 seconds | forgotten |
| 10 pictures a second, asked after about 2 minutes | forgotten |
| SikaDive, still screen, asked after about 2 minutes | **remembered** |
| SikaDive, after 80 clicks and about 2 minutes | **remembered** |

These are our own scripted sessions on a test screen (December 2026), not a guarantee: a screen that never
stops moving — a playing video, a very long run of clicks — still uses the memory up, about three times
more slowly than before. A side effect of sending less: SikaDive also uses less internet.
[How it works, in detail](docs/USAGE.md#how-long-the-ai-remembers-inside-one-session).

## Features

| | |
|---|---|
| 🧠 **Long memory** | The AI keeps your task in mind through a long spoken conversation: SikaDive does not flood its memory with repeated pictures of the same screen. [See above](#long-memory-the-ai-keeps-hold-of-your-task). |
| 🤝 **Tasks from Claude** *(experimental)* | Claude can hand SikaDive a hands-on job on your screen — test an app, collect settings — through `sikadive mcp`. The task is kept until it is finished: stated again before the AI's short memory runs out, compacted into a summary, and saved with its log in a folder of its own on your computer. [How it works](docs/USAGE.md#tasks-from-claude-sikadive-mcp). |
| 🎙️ **Ask by voice or text** | Talk naturally or type your question. Answers come back as speech, text and drawings. |
| ✍️ **Answers drawn on your screen** | Arrows, boxes, underlines and labels over any app — and you can click straight through them. |
| 🧹 **A tidy screen** | Each new answer replaces the one before it, so answers never pile up. If you like, a finished answer can also clear itself once you have had time to read it. |
| 💬 **Conversation view** | Your questions and the AI's replies as chat bubbles, not buried in a log. |
| 🖱️ **Hands-on help, when you allow it** | The AI can click, scroll and type for you. **Esc Esc** stops everything at once. |
| 🧭 **Simple for a first-time user** | Ask shows three things: what to do now, Connect, and the box to type in. A colour tile per section — Ask, Activity, Settings, Account, Help — and everything expert waits under Settings › Advanced. |
| 🔤 **Big, readable text** | 130 % UI size by default, 100–150 % in Settings, in a light cream theme with colour tiles or its dark version. |
| 🟢 **Always know the state** | A status badge (Ready · Connecting · Live), plus your Codex quota — named by its period, such as weekly — and the internet data used. |
| 🔒 **Private by design** | Nothing is sent until you connect, and only the window you pick in the system share dialog. |
| 👂 **Offline wake word** | Optional hands-free start and stop, recognised on your computer. |
| 🧩 **Your own shortcuts** | Allowlisted local commands (`@ff`) the AI may run and read back. |
| 🖥️ **Multi-monitor, many desktops** | GNOME, KDE Plasma, Hyprland, Sway, Niri, X11 and Windows 10/11. |

## How it works

<div align="center">

<a href="docs/media/sikadive-demo.mp4"><img src="docs/images/sikadive-demo.webp" width="820" alt="Animated walkthrough of SikaDive: a question is asked in the SikaDive window, the answer is drawn over a code editor, then the Settings section and the Esc Esc stop are shown."></a>

<sub>A short, silent walkthrough with captions, made from real SikaDive screens and a real recording of its offline drawing test.
<a href="docs/media/sikadive-demo.mp4">Watch the full video (MP4)</a></sub>

</div>

1. **Open it.** Run `sikadive`. The window opens on **Ask**.
2. **Sign in** once with your own ChatGPT account — the button is in the dark tile at the top right.
3. **Connect**, then pick the window or screen to share in your desktop's own dialog. Nothing from your
   screen or microphone is sent before this step.
4. **Ask** out loud, or type a question and press Enter.
5. **Read the answer on your screen.** Arrows, boxes and notes are drawn over the app, and you can click
   straight through them. It stays while you ask follow-up questions, and the next answer replaces it.
6. **Keep it out of the way.** Shrink the window to a small pill, or drag it anywhere by any empty space.
7. **Stop at any time.** Press **Esc** twice in the SikaDive window: the session ends, the mouse and
   keyboard are released and the drawings clear.

## Screenshots

<div align="center">

<img src="docs/images/sikadive-bar.webp" width="820" alt="The SikaDive window on first run, over a code editor: a dark rail of colour tiles for Ask, Activity, Settings, Account and Help; a yellow tile with the status and a bold heading, Sign in to get started; a dark tile with usage, the Sign in button and the microphone; three colour tiles with questions to try; and one bar with the question box, three dots that open into the session's switches, and Send.">

<sub><strong>Ask</strong> — what to do now, the one main button, three questions to try and the box to type in.</sub>

<br><br>

<img src="docs/images/sikadive-settings.webp" width="820" alt="SikaDive Settings in plain language, in three groups: Appearance (text size, theme), Voice (microphone on at start, wake word, speak replies aloud) and Screen and control (draw answers on screen, how long answers stay, connect on open, keep running in the tray), with Advanced settings below.">

<sub><strong>Settings in plain words</strong> — every option explains itself; expert options wait under Advanced.</sub>

<br><br>

<img src="docs/images/sikadive-pill.webp" width="520" alt="The compact SikaDive pill above a code editor: a short Ask box, the microphone button, Sign in, and buttons to open the full window or close.">

<sub><strong>The compact pill</strong> — stays out of your way until you need it.</sub>

<br><br>

<img src="docs/images/sikadive-ink.webp" width="820" alt="Click-through ink over a code editor: an orange arrow, a cyan box and a green underline with labels.">

<sub><strong>Click-through ink</strong> — the drawings never block the app underneath.</sub>

</div>

## Get started

SikaDive is built from source for now (packages are on the [roadmap](GOAL.md)).

```sh
git clone https://github.com/AhmedSayedSk/sikadive && cd sikadive
tools/sikadive/build.sh build          # builds in Docker; the program lands in dist/
```

Then:

```sh
dist/sikadive --demo                   # 1. try the click-through ink offline — no account needed
dist/sikadive                          # 2. open SikaDive, press Sign in, then Connect
```

On GNOME, run `dist/sikadive --install-gnome-extension` once for the drawing overlay, then log out and in.
Windows, native builds, configuration, wake word, local actions and diagnostics are in the
**[full guide](docs/USAGE.md)**.

> [!NOTE]
> `sikadive` is the command you run. The engine files beside it keep Freefall's names (`freefall`,
> `freefall-rtc`, `freefall-wayland`) so upstream fixes merge cleanly — keep them all in one folder.
> Your settings are saved in a folder named `freefall` for the same reason.

## Privacy and safety

- **Nothing leaves your computer until you press Connect.** The offline demo makes no network connection.
- **You choose what is shared** — one window or screen, in your desktop's own share dialog.
- **Remote control is opt-in** in the same dialog, and **Esc Esc** stops the session and releases all input.
- **Your sign-in token** goes only to OpenAI's sign-in and ChatGPT servers.
- **You can see what a session uses** — the usage card shows your Codex quota and the internet data sent
  and received.
- Close windows with private data before you connect: everything visible in the shared window is sent.

> [!IMPORTANT]
> SikaDive is unofficial and not made or endorsed by OpenAI. Skydive is an OpenAI service; live sessions
> use your ChatGPT account's quota.

## Roadmap

Arabic and right-to-left text, an "always hide" list for private apps, safer defaults and installable
packages. Progress is tracked in [GOAL.md](GOAL.md).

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

### Does it remember what we were talking about?
Within one connection, yes — and the last answer stays on screen so a follow-up has something to point
at. The service's memory is counted in pictures of your screen, so SikaDive does not re-send a screen
that has not changed and sends at most 3 pictures a second when it does; see
[How long the AI remembers](docs/USAGE.md#how-long-the-ai-remembers-inside-one-session). A new connection starts with an empty memory on the service's side, so SikaDive hands it a short
recap of the conversation so far (your typed questions and the answers). Spoken questions are not
written down on your computer, so the recap cannot include them. **Clear log** in Activity empties it.

### Do answers stay on my screen?
Only one at a time. A new answer replaces the one before it; the last answer stays so the AI can still
see it when you ask a follow-up. To change this, open Settings → Screen and control → **Answers stay on
screen**: **Until next** (default), **Auto** (a finished answer also clears itself after 15 to 90
seconds, longer for longer text) or **Always**.

### How much internet does SikaDive use?
None until you connect. During a session your screen is sent as video, at up to about 3 Mbps while the
picture changes. The usage card in the window shows the total and the current speed.

### Does SikaDive cost money?
SikaDive itself is free. Skydive sessions use the quota of your own ChatGPT / Codex plan; the usage card
shows how much of it is used.

### How is SikaDive related to Freefall?
SikaDive started as a fork of [Freefall](https://github.com/colonelpanic8/freefall) by Ivan Malison and
keeps its protocol and platform code. SikaDive adds its own sidebar design, plain-language settings,
conversation view, status badge, usage card, answers that tidy themselves, larger UI and branding, and
merges upstream fixes regularly.

### Who makes SikaDive?
[Sikasio](https://sikasio.com), led by Ahmed Sayed Sk — see [Maintainer](#maintainer). Source at
[github.com/AhmedSayedSk/sikadive](https://github.com/AhmedSayedSk/sikadive). Issues and pull requests are
welcome.

## Maintainer

**Ahmed Sayed Sk** — Technical Founder, [Sikasio](https://sikasio.com) · Cairo, Egypt

Building autonomous AI workflows, realtime apps and scalable SaaS.

- Email: [ahmed@sikasio.com](mailto:ahmed@sikasio.com)
- Website: [sikasio.com](https://sikasio.com)
- GitHub: [@AhmedSayedSk](https://github.com/AhmedSayedSk)

For bugs and feature ideas, please [open an issue](https://github.com/AhmedSayedSk/sikadive/issues); for
partnerships, custom builds or anything private, email directly.

## Credits and licence

SikaDive is © 2026 Sikasio and released under the [MIT licence](LICENSE). It is built on
[Freefall](https://github.com/colonelpanic8/freefall), © 2026 Ivan Malison, also MIT — thank you.
Skydive, ChatGPT and Codex are OpenAI services; SikaDive is not affiliated with OpenAI.
