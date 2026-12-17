# Review and delivery note — SikaDive walkthrough film

Reviewed 2026-12-17 against `SPEC.md`. Read this before changing anything.

## What was delivered

| File | What it is |
| --- | --- |
| `docs/media/sikadive-demo.mp4` | 1920 x 1080, 30 fps, 49.4 s, 1482 frames, H.264 High yuv420p, faststart, no audio stream, 8.72 MB |
| `docs/images/sikadive-demo.webp` | animated WebP of the whole film, 960 x 540, 12 fps (identical frames merged), loops forever, 4.88 MB |
| `docs/images/sikadive-demo-poster.webp` | one still, 1920 x 1080, the frame at 21.5 s ("The answer is drawn on your screen"), 70 kB |

The MP4 is the HyperFrames delivery render remuxed with `+faststart` (stream copied, not re-encoded).
The master stays in `renders/` (ignored by `.gitignore`, like `.hyperframes/`).

## Creative calls

- The brief fixed the seven steps and their order, so no alternative storylines were written.
- Everything that looks like SikaDive is a capture from `dist/shots`. Added on top: a mint outline
  ring round a real control, a cursor, the question typed into the real prompt field, and a ramp
  that dissolves the window into the wallpaper under the caption.
- The captures are the signed-out first run. The button on screen reads "Sign in"; there is no
  capture of a "Connect" button or of a live session, so neither is drawn. Connecting and the share
  dialog are one schematic card on the brand ground, tagged "Illustration".
- The proof is the real recording of the offline drawing test, at normal speed, tagged as such.
  Its own banner line ("SikaDive Demo - ...") is above the frame at 1.3x.
- The pill shot rearranges real crops: the Ask window folds into the real pill, then the pill crop
  is moved by the film. The app supports both, but neither move is a recording of the app.
- Title and end grounds are #01352d, the mark's own tile colour, instead of #04342c, so the mark's
  tile has no visible edge. The share card and the caption cards use #04342c.
- Type is Ubuntu, the face the app itself uses, added as four woff2 files in `assets/fonts`
  (Ubuntu Font Licence). The typed question uses Ubuntu Light 17.5 px to match the field.
- Silent on purpose: no licensed music exists in the project. To add a bed later, place an
  `<audio id>` on the root and re-render.

## Caption changed after the first render

Caption 7 of the proof shot was "Finished answers clear themselves". It was replaced, on the owner's
instruction, by "The next answer replaces the last one" (same shot, same timing 25.35-28.35 s, same
"Real recording" tag). Note the picture under it: the recording at that moment shows the drawing
test erasing two strokes (24.98 s) and then clearing everything (26.99 s). It does not show a second
answer arriving in place of the first. The words are true of the app; the footage is not a picture
of them.

## Notes from the review pass (all fixed unless marked)

- t=3.6 s · open · the cursor sat inside the wide framing before it was needed → parked below
  every framing · the click at 9.9 s stays.
- t=14-19 s · ask · the caption cut across the usage card and the lower rows → camera 10 px lower
  and a ramp into the wallpaper from y=765 · mic ring, chips and prompt stay clear.
- t=19-28 s · proof · the 1.4x framing cut the editor's left edge mid-word → 1.3x from the editor
  edge to the right edge of the drawn box · the tag stays top right.
- t=28.6 s · pill · the cursor was visible at rest; the pill filled only 37 % of the width at
  1.6x → cursor parked off-frame, push to 2x (46 %), drag ends 28 px above the caption.
- t=29.2 s · pill · window and pill were both on screen during the fold → the window fades by
  0.88 s, the pill arrives from 0.82 s.
- t=33-38 s · settings · rows showed above and below the caption → the same ramp; the scroll ends
  between the Account and Help rows so no row is cut by the top edge.
- t=37.9 s · settings → help · the ramp lay over the white editor at the cut → it fades in only once
  the Help pane fills the frame, and out again before the usage card.
- t=39-41 s · help · the header was cut through its subtitle → framing starts 16 px lower.
- t=42.5 s · help · the ring round the usage card touched the Sign in button → 4 px shorter.
- captions · 58 px → 62 px; every caption holds 3.0 s or longer.
- timeline · the capture images had no authored duration and were listed as 3 s clips → each is
  now a timed clip spanning its scene. A re-render compared frame by frame with the one before
  gave SSIM 0.9997 at worst, so nothing moved.
- P2, kept · t=30-32 s · the caption covers two lines of the editor's text in the pill shot.
- P2, kept · the fold from window to pill squashes the window for about 0.2 s.

## Measured

- `npx hyperframes check --json`: ok, 0 errors. Layout sampled at 10 times, contrast 24 of 24
  passed, craft sweep 396 samples.
- ffprobe on the MP4: duration, size, fps, frame count, pixel format, one video stream;
  `hyperframes audio` reports no audio stream.
- The WebP container parsed: canvas, loop count, 545 stored frames, 49 416 ms in total.
- Recording events read from the source file's frame times: 0.95, 2.57, 4.57, 6.58, 8.59 s.

## Looked at

- Snapshots at the start, middle and end of every shot, the review sheets (beats, 14 seam strips,
  phone width), and close frames of the fold, the iris, the aperture and the match cut.
- 16 frames decoded from the final MP4, 2 from the final WebP, and the poster.

## Not checked by anyone

- Nobody has watched the film play at speed, in the preview or in a player: every judgement
  above is from still frames. Pacing, the feel of the camera moves and the whip are unverified.
- The WebP was decoded frame by frame, not seen animating in a browser or on GitHub.
- No sound exists, so nothing was heard.

## Warnings kept on purpose

- `timeline_track_too_dense` (captions.html, 11 timed elements): every caption lives on one
  captions track by design.
- `film_silent`: silence was asked for.
- info `text_occluded` at 13.72 s: the label "A window" is under the growing aperture for a moment.
- info `audio_none`: as above.

## Weakest shot, and what would improve the film

- The proof shot. The source recording holds only 13 distinct frames in 10 s, so the drawings pop on
  instead of being drawn, and the test's labels ("Try clicking right through this overlay!",
  "Zero account · Zero input injection") are developer copy. A recording of a real answer over the
  typo on line 19, at 30 fps, would make this the payoff it should be, and would let the
  "replaces the last one" caption sit over a real replacement.
- A capture of the signed-in window with the Connect button would let step 2 be shown, not
  described.
- The captures are bitmaps pushed in 1.3-2x: fine at README width, slightly soft full-screen. A 2x
  capture would fix it.
- Not in the captions: "with your permission the AI can click and type" (visible only as a row of
  the Help capture, 39-44 s).
- The Settings capture shows the wake phrases "hey freefall" / "stop freefall" (34-37 s) and the
  Help capture shows "based on Freefall" (42-44 s): real UI text, left as captured.
