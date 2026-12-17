# Review and delivery note — SikaDive walkthrough film

Reviewed 2026-12-17 against `SPEC.md`, after the film was rebuilt on the "Candy blocks" interface.
Read this before changing anything.

## What was delivered

| File | What it is |
| --- | --- |
| `docs/media/sikadive-demo.mp4` | 1920 x 1080, 30 fps, 49.8 s, 1494 frames, H.264 High yuv420p (BT.709), faststart, no audio stream, 8.70 MB |
| `docs/images/sikadive-demo.webp` | animated WebP of the whole film, 960 x 540, 12.5 fps (80 ms steps, identical frames merged), loops forever, 4.39 MB |
| `docs/images/sikadive-demo-poster.webp` | one still, 1920 x 1080, the frame at 6.7 s (the whole new window, "Open SikaDive"), 66 kB |

The MP4 is the HyperFrames delivery render remuxed with `+faststart` (stream copied, not re-encoded).
The WebP is made from that render through RGB, so its colours match the palette. The poster is the
composition's own frame at 6.7 s, not a frame of the H.264. The master stays in `renders/` (ignored
by `.gitignore`, like `.hyperframes/`).

## What changed in this rebuild

- Every product shot now uses the captures of the new interface (cream window, dark rail of icon
  tiles, yellow hero tile, dark tile with the main button, colour question tiles, one bottom bar).
  All rings, cursor paths, camera poses, the typed-text patch and the ramps were measured again
  from those captures; the numbers are in `SPEC.md` under GEOMETRY.
- The brand world moved from deep green to the product's own cream, ink and tile colours. Type is
  Outfit (ExtraBold for display and captions), three TTF files and the OFL text in `assets/fonts`.
  The Ubuntu files were removed: nothing uses them.
- Assets: `win-ask.png`, `pill.png`, `editor-small.png`, `bar-settings.png` (1920 x 1240),
  `bar-help.png` and `ink-demo.mp4` (the new recording, converted to constant 30 fps, BT.709) were
  replaced. `bar-ask.png` and `editor.png` were removed: the Ask page is used only as the window
  crop, and the wide editor capture is no longer used.
- Length 49.4 s -> 49.8 s: the pill shot gained 0.4 s so the cursor can press the real shrink
  button, which now sits at the foot of the rail. Everything after 28.7 s moved 0.4 s later.

## Creative calls

- The brief fixed the seven steps and their order, so no alternative storylines were written.
- Everything that looks like SikaDive is a capture from `dist/shots`. Added on top: an outline ring
  round a real control (ink with a yellow line outside it), a cursor, the question typed into the
  real question box, a cream ramp that dissolves a long page under the caption, and the captions.
  The press tints the old film painted on buttons are gone: a press is the cursor alone.
- The captures are the signed-out first run. The main button reads "Sign in" and the usage reads
  "Codex —"; there is no capture of a "Connect" button or of a live session, so neither is drawn.
  Connecting and the share dialog are one schematic card, tagged "Illustration".
- Sign in is shown where it now is: the dark tile at the top right of the Ask page. No caption names
  a place on screen, so no caption had to change for that.
- The open, Ask and pill shots rebuild the capture desktop from real crops at their captured places:
  wallpaper, the editor (510, 500), the window (427, 150), the pill (739, 150). Open and pill are
  framed at 1.1-1.15x so the whole window sits above the caption and the caption covers the three
  code lines that show under it. In the Ask shot the editor behind the window is left out, so the
  caption does not sit on half-cut code.
- The proof is the real recording of the offline drawing test, at normal speed, tagged as such.
  Its own banner line ("SikaDive Demo - ...") is above the frame at 1.3x.
- The pill shot rearranges real crops: the window folds into the real pill, then the pill crop is
  moved by the film. The app does both, but neither move is a recording of the app.
- The last Help beat no longer goes to a usage card: the Help page has none now. The ring is on the
  "Internet use" row, whose own first sentence is the caption.
- The step chip of each caption takes a tile colour (1 yellow, 2 mint, 3 coral, 4 violet, 5 mint,
  6 blue, 7 yellow).
- Silent on purpose: no licensed music exists in the project. To add a bed later, place an
  `<audio id>` on the root and re-render.

## Caption changed in this rebuild

The third caption of the proof shot was "The next answer replaces the last one". The footage under
it shows two strokes being erased (24.99 s) and then everything being cleared (27.00 s); it never
shows a second answer arriving. It now reads **"Drawings can be erased or cleared"**, which is what
the picture shows. The old sentence is still true of the app (Settings › Answers stay on screen ›
Until next, visible at 37 s); to put it back, change the `cap7` variable in
`compositions/captions.html`, and accept that the footage does not show it.

All other captions were checked against the new captures and kept: the Help page still says
"Press Esc twice ..." and "Nothing is sent until you connect".

## Notes from the review pass (all fixed unless marked)

- t=6-10 s · open · the wide editor capture left a half-hidden line of code above the window in the
  2x framing → the desktop is now the capture's own (small editor under the window), and the top of
  the 2x framing is plain wallpaper · ring and click on Sign in stay.
- t=4-7 s · open · three code lines showed under the caption, the last one at the frame edge →
  framing 1.1-1.15x with the whole window above the caption, the lines behind the card.
- t=9 s · open · the ring round Sign in touched the microphone button → 2 px gap round the button.
- t=14-19 s · ask · the editor's code was cut by the caption and by the bottom edge → the window
  crop on the wallpaper alone · microphone ring, bottom-bar ring and typed text stay.
- t=17 s · ask · the typed question sat 1.3 px above the placeholder's baseline → moved down.
- t=28.4-29 s · pill · the fold started with no cause → cursor and ring on the real shrink button.
- t=29 s · pill · a code line touched the caption's lower edge → same 1.15x framing as the open shot.
- t=32-33 s · pill · the crops' corners showed the capture's dark anti-aliasing over the white
  editor → the crops are clipped at radius 34 (the window's own is 30).
- t=33-38 s · settings / t=39-45 s · help · rows showed through under the caption → cream ramp from
  y=770, fully opaque by y=832, clipped to the window; the clip follows the camera.
- t=0 s · title · the candy blocks popped on after the first frame → they are on from frame 0.
- deliverables · the first WebP dropped the end card's 2.9 s hold (frame dropping left the last
  frame with one step) and its colours were off (BT.709 footage passed to the encoder as BT.601)
  → fixed step of 80 ms without frame dropping, encoded through RGB: 49.84 s, colours within a
  few levels of the palette.
- P2, kept · t=38.3 s · settings → help · the window gets shorter at the cut. That is real: the
  window is sized to its page.
- P2, kept · settings and help · the dark rail fades into cream with the page under the caption.
- P2, kept · t=29.5 s · the fold from window to pill squashes the window for about 0.2 s.
- P2, kept · t=30-33 s · the caption covers two lines of the editor's text in the pill shot.
- P2, kept · t=5-7 s and 28.4-29.2 s · one code line shows as a sliver under the window's lower
  edge, exactly as in the capture.

## Measured

- `npx hyperframes check`: passed, 0 errors. Layout sampled at 10 times, contrast 24 of 24
  passed, craft sweep 399 samples, runtime 0 errors.
- ffprobe on the MP4: duration 49.8 s, 8 699 079 bytes, 30 fps, 1494 frames, yuv420p, BT.709 tags,
  one video stream and no audio stream; `moov` precedes `mdat`.
- The WebP container parsed: canvas 960 x 540, loop count 0, 452 stored frames, 49 840 ms in total,
  last frame held 2 880 ms. 4 387 890 bytes.
- Colours sampled in the decoded MP4, WebP and poster against the palette (yellow, coral, blue,
  violet, cream, ink, mint, wallpaper): within 6 levels a channel.
- Recording events read from the source file's frame times: 0.95, 2.57, 4.58, 6.59, 8.60 s.
- Geometry read from the capture pixels (window, rail, tiles, buttons, rows), not estimated.

## Looked at

- Snapshots at the QA moments of `SPEC.md` and around every change: contact sheets of about 95
  frames over the session, some 20 of them at full size; the beat sheet and the phone-width sheet
  of the review set and 3 of its 14 seam strips (ask -> proof, pill -> settings, settings -> help);
  and zoomed crops of the window corner, the pill corner, the microphone ring and the question box
  before and after typing.
- 20 frames decoded from the final MP4 (as one sheet at 640 px a frame), 4 from the final WebP,
  and the poster.

## Not checked by anyone

- Nobody has watched the film play at speed, in the preview or in a player: every judgement
  above is from still frames. Pacing, the feel of the camera moves, the whip and the slow opening
  push are unverified.
- The WebP was decoded frame by frame, not seen animating in a browser or on GitHub.
- No sound exists, so nothing was heard.
- The README's alt text for the preview was read and still describes the film; it was not edited.

## Warnings kept on purpose

- `timeline_track_too_dense` (captions.html, 11 timed elements): every caption lives on one
  captions track by design.
- `film_silent`: silence was asked for.
- info `text_occluded` at 13.83 s: the label "A window" is under the growing aperture for a moment.
- info `audio_none`: as above.

## Weakest shot, and what would improve the film

- The proof shot, as before. The source recording holds only 13 distinct frames in 10 s, so the
  drawings pop on instead of being drawn, and the test's labels ("Try clicking right through this
  overlay!", "Zero account · Zero input injection") are developer copy. A recording of a real answer
  over the typo on line 19, at 30 fps, would make this the payoff it should be, and would let a
  "the next answer replaces the last one" caption sit over a real replacement.
- A capture of the signed-in window with the Connect button would let step 2 be shown, not
  described; a capture with a session running would let the dark tile's usage be shown counting.
- The captures are bitmaps pushed in up to 2x: fine at README width, soft full-screen (most in the
  2x Sign in shot and the 2x pill shot). A 2x capture would fix it.
- The open and pill shots show the whole window at 1.15x, so its smaller text is about 19 px in
  the frame; the closer shots that follow carry the reading.
- Not in the captions: "with your permission the AI can click and type" (visible only as a row of
  the Help capture, 39-45 s).
- The Help capture's footer line ("... based on Freefall · MIT licence · not affiliated with
  OpenAI") is in frame for about 0.4 s at the cut at 38.3 s: real UI text, left as captured.
