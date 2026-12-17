# GOAL — SikaDive (our fork of Freefall)

**Goal:** turn Freefall into **SikaDive** — Sikasio's own client for OpenAI Skydive — with a bigger,
clearer UI, Arabic support and safer defaults, while it stays easy to pull upstream fixes from
[colonelpanic8/freefall](https://github.com/colonelpanic8/freefall). Every screen and the README say
"forked from Freefall" and keep its MIT licence and author credit.

- Fork: <https://github.com/AhmedSayedSk/sikadive> · remotes `origin` (this fork) and `upstream`
  (the original), based on upstream `431509c` (v0.11.1).
- Build: `tools/sikadive/build.sh` (Docker, same packages as upstream CI).
- Run: `dist/sikadive` (no arguments opens the window).
- Logo concepts: `branding/sikadive/sikadive-logo-1..4.png`.

## Decisions (2026-12-17)

- [x] Control bar layout: **B — spotlight with conversation** (status chip for what is shared,
      conversation with RTL Arabic, large input + mic + Send, Codex usage meter, Esc Esc).
- [x] Logo: **1 — ink-stroke S ending in a cursor** (`branding/sikadive/sikadive-logo-1.png`)
- [x] Name: **SikaDive**; GitHub repo renamed to `sikadive`
- [x] Expanded panel: **H — sidebar app** (left rail Ask / Activity / Settings / Account / Help
      with the Codex usage card; plain-language settings rows, full editor under "Advanced settings")
- [x] Command: **`sikadive`** — the same program under its own name; the engine files keep
      Freefall's names
- [x] Answers on screen: **one at a time by default** ("Until next": the next answer replaces the
      last, which otherwise stays so a follow-up keeps its context), with "Auto" (also clears after
      a reading time) and "Always" as choices

## Ground rules for the fork

- Rename the **brand layer only** (window title, wordmark, icon, About, README, desktop entry).
  Keep the binary names, config paths (`~/.config/freefall`) and crate name, so upstream merges stay clean.
  The command people run, `sikadive`, is a link to the `freefall` engine file — nothing in the engine is renamed.
- Never push to upstream or open PRs there unless asked. No AI attribution in commits.
- Run it sandboxed (bubblewrap with its own home and a filtered D-Bus); never give it the real home.
- Every build: `cargo fmt --check`, `cargo clippy -D warnings`, the 411 Rust + 42 Kotlin tests.

## Findings from the review (2026-12-17)

### UI
1. **Text is small** — the bar draws at 12–14 px (`FontId::proportional(12.0/12.5/14.0)` across
   `src/bar.rs`) and has no UI-scale setting. On a 1080p+ screen the collapsed bar reads "Ask Skydiv…".
2. **Settings mix everyday and expert options** — "Portal input auto/eis/dbus", capture FPS and
   Hyprland monitors sit beside theme and reasoning. Needs Basic / Advanced.
3. **No conversation view** — replies show only as ink or in the raw Log; nothing to scroll back to.
4. **No quota display** — the app already reads `wham/usage` (plan, % used) in `--doctor` but the bar never shows it.
5. **No live "what is shared / is control allowed" status** in the bar.
6. **Arabic is drawn but not shaped in the bar** — `src/fonts.rs` already loads a system Arabic face
   (e.g. Noto Sans Arabic) as a fallback, so glyphs appear, but egui does no joining or bidi: words show
   as separate letters in left-to-right order. (`cosmic-text` shapes the ink labels correctly.)
7. **`src/bar.rs` is one 10,070-line file** — every UI change is risky; split by panel.

### Expected issues / risks
8. **Undocumented service + borrowed Codex CLI client id** (`app_EMoamEEZ…`): can break or be
   blocked any day. Needs a clear "service changed" error instead of silent failure.
9. **GNOME overlay extension accepts `SetPng` from any session-bus client** — any local app could
   paint fake UI over the screen. Check the caller, or pass the image as an fd from the app only.
10. **Ink goes through a PNG file per frame** (`$XDG_RUNTIME_DIR/freefall-overlay-<pid>.png`) — extra
    CPU and latency; shared memory or fd passing would be smoother.
11. **GNOME overlay covers the primary monitor by default**, and a new extension needs a re-login.
12. **Sign-in opens a browser with `xdg-open`** — inside our sandbox that started a sandboxed
    Firefox. Use the OpenURI portal so it opens the user's real browser.
13. **The bar writes no log file** — after a crash there is nothing to read. Add a rotating log in
    `~/.local/state/freefall/`.
14. **~100 `unwrap`/`expect` in non-test code** (planner 24, portal 13, session/ink/browser/linux 10
    each) — a panic mid-session must still release held keys and clear ink.
15. **Microphone is on by default** in desktop sessions — make it an explicit choice.
16. **No privacy shield** — when the whole screen is shared, nothing hides password managers,
    terminals or mail. Add an "always hide" list and a one-key pause.
17. **Fast, unsigned releases** (11 versions in 2 days, no provenance attestation). Our fork pins a
    reviewed upstream commit and builds its own release.

## Roadmap

### Phase 0 — Fork and baseline ✅
- [x] Code review: no malware; tokens go only to auth.openai.com / chatgpt.com
- [x] Sandboxed install (bubblewrap), sign-in, real Skydive session passed
- [x] Fork + clone + `upstream` remote
- [x] Logo concepts and UI options canvas

### Phase 1 — Build pipeline
- [x] Docker build environment: `tools/sikadive/build.sh` (image `personal-sikadive-build`, volumes `personal-sikadive-cargo` / `-target`, 8 GB cap)
- [x] Fork builds green: fmt, clippy `-D warnings`, 474 tests, release binaries in `dist/` (2026-12-17)
- [x] The sandbox launcher runs the fork's build instead of upstream's AppImage
- [x] `sikadive` command: the build adds `dist/sikadive` (a link to the engine file `freefall`). Started
      under that name it opens the window and targets this desktop, so `--mode linux --bar` is no longer
      needed; an explicit `--mode` is still respected, and `freefall` behaves as before (2026-12-17)
- [x] Test suite: 363 passing after today's changes (2026-12-17)
- [ ] Package the fork as an AppImage (`packaging/build-appimage.sh`) with SikaDive icons
- [ ] Windows build from this fork's script — `tools/sikadive/build.sh` makes the Linux binaries only

### Phase 2 — SikaDive brand
- [x] Logo 1 → `src/brand/` (mark 128 px, wordmark light/dark); icons 64–512 px in `branding/sikadive/`
- [x] Window title, tray, sign-in text, README header and desktop entry say SikaDive; "forked from Freefall" credit
- [x] Credit + MIT licence kept intact
- [ ] `packaging/` icons, desktop file and AppStream metadata for the SikaDive name
- [x] SikaDive README (banner that reads on light and dark GitHub, features, own screenshots and demo,
      privacy, FAQ); upstream reference moved to `docs/USAGE.md`; Sikasio line added to LICENSE
- [x] Demo overlay text says SikaDive
- [x] Screenshot pipeline: `tools/sikadive/shots.sh` — private Xvfb desktop for the bar, private
      headless Sway for the ink demo; nothing from a real desktop is captured
- [x] Panel redesign — option H picked from four (E tabs, F chat + drawer, G tiles, H sidebar)
- [x] Screenshots regenerated for the sidebar window (Ask, Settings, Advanced settings, Help, pill) —
      `SIKADIVE_BAR_EXPANDED`, `SIKADIVE_BAR_SECTION` and `SIKADIVE_BAR_PANE` open the window in a
      known state for `shots.sh` (2026-12-17)
- [x] README, usage guide and `llms.txt` use the `sikadive` command and describe the sidebar window,
      the answer rules and internet usage; README gains a "How it works" walkthrough (2026-12-17)
- [ ] Walkthrough video — in progress: `docs/media/sikadive-demo.mp4` with an animated preview and a
      poster in `docs/images/` (the README already points to the video and the preview)
- [x] Default wake phrases are "hey sikadive" / "stop sikadive" (2026-12-17). The recogniser also
      accepts the English spellings of how the name sounds (`SIKADIVE_HEARD_AS` in `src/wake/bpe.rs`)
- [ ] Try the new wake phrase with real voices; tune the spellings or the threshold if it mishears

### Long memory — the headline feature (2026-12-17)
- [x] Found why the AI forgets a spoken task after a few sentences: the service's memory is counted
      in pictures of the screen. Scripted sessions (a code word, a wait, then the question): forgotten
      after ~40 s at 10 pictures a second, remembered after 2 min at 1 a second
- [x] An unchanged screen is not sent again, one refresh every 5 s (`frame_digest`, `STILL_REFRESH` in
      `src/session.rs`); planner sessions keep the steady stream
- [x] Default `fps` 10 → 3 and default thinking effort low → medium (`src/config.rs`)
- [x] The model is told the session is one conversation (`CONTINUITY` in `src/protocol.rs`)
- [x] A recording (`--trace`) now holds the instructions sent and every moment you spoke
- [ ] The app's own task memory, handed back to the model on a screen that never stops moving
      (needs local speech-to-text; a first typed reminder was not picked up by the service)

### Phase 3 — Bigger, clearer UI
- [x] "Candy blocks" design (option B of the 2026-12-17 canvas): cream ground, colour tiles, a dark
      rail with one tile per section; Ask reduced to the next step, Connect and the question box;
      session options, instructions and the planner moved to Settings › Advanced › This session
- [x] A press moves the window only after 12 points of travel, so a click on a control is never
      taken as a window move
- [x] UI size setting: 100 / 115 / 130 / 150 %, default 130 % (`ui_scale` in config.toml)
- [x] Layout B: status chip, conversation bubbles, larger prompt row, Codex usage meter
- [x] Option H sidebar: `src/bar/sidebar.rs` — rail, section header, plain-language settings
      (Appearance, Voice, Screen and control), Account and Help sections; Basic / Advanced split
- [x] One component kit for the whole window: `src/bar/kit.rs` — 32-point controls, cards, and rows
      with a name, a one-line explanation and a control; the header's status badge, microphone, shrink
      and close buttons share one size and shape (2026-12-17)
- [x] Ask: an empty conversation tells you the next step and offers three questions to try; a
      confirmation request or the sign-in panel shows in every section, not only in Ask
- [x] Drag the window from any empty space; it remembers whether it was left as the full window or
      the pill, and the first run opens the full window
- [x] Answers no longer pile up: `src/session/answers.rs` — a new answer replaces the one before it, a
      finished answer leaves after a reading time (15–90 s, from the AI's last action), and the status
      note clears 8 s after the AI goes idle. Setting "Answers stay on screen": Auto / Until next /
      Always (`answers = "auto" | "next_answer" | "keep"` in config.toml)
- [x] Internet usage in the usage card: session total, live upload speed, sent / received on hover —
      from the WebRTC byte counters, once a second
- [x] Advanced settings de-duplicated: nothing from the plain-language groups is repeated, and only
      the rows that apply to the desktop are shown
- [x] Pill prompt shortened to "Ask…" (it was cut to "Ask Skydiv…" at 130 %)
- [ ] Show the shared window and whether control is allowed

### SEO / GEO
- [x] GitHub description + 20 topics; README "What is SikaDive?" + FAQ; `llms.txt`; `CITATION.cff`
- [x] GitHub About: homepage https://sikasio.com, description markets SikaDive (credit stays in README + LICENSE)
- [ ] Upload `docs/images/sikadive-social-preview.png` in GitHub Settings → Social preview (web only)
- [ ] A GitHub Pages site (landing + demo) once the first SikaDive release ships

### Phase 4 — Safety and privacy
- [ ] Mic off by default; "always hide" app list; one-key pause
- [ ] Overlay D-Bus caller check; OpenURI sign-in; rotating log file
- [ ] Panic-safe input release

### Phase 5 — Arabic and RTL
- [ ] Arabic font fallback in the bar, then shaping/bidi for prompts and replies
- [ ] Arabic UI strings (optional)

### Phase 6 — Code health
- [ ] Split `bar.rs` by panel; cut the non-test `unwrap`s; tests for each change

### Phase 7 — Packaging
- [ ] Installable packages (AppImage, deb, rpm) — none built yet; SikaDive runs from `dist/` after a
      source build
- [ ] Ship the sandbox in the repo (launcher or Flatpak manifest) so it is never run unsandboxed

## Upstream sync

`git fetch upstream && git log --oneline HEAD..upstream/main` — review every new upstream commit
the way v0.11.1 was reviewed before merging it.
