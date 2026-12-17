# SikaDive — product walkthrough film (README)

GOAL:    A first-time visitor of the GitHub README can say, after one silent viewing, how SikaDive
         is used: open it, sign in and connect, ask, read the answer drawn on the screen, shrink it
         to a pill, and stay in control.
OUTPUT:  HyperFrames, 1920 x 1080, 30 fps. Delivered as docs/media/sikadive-demo.mp4 (H.264
         yuv420p, +faststart), docs/images/sikadive-demo.webp (animated, 960 px wide) and
         docs/images/sikadive-demo-poster.webp (one still).
TIME:    49.4 s x 30 fps = 1482 frames. Silent on purpose: the README preview plays muted and the
         project holds no licensed music, so no bed, no effects, no voice.
STORY:   The owner's brief fixed the seven steps and their order, so no alternative storylines
         were written. One viewer, one task: a Python file with a typo on screen; the viewer opens
         SikaDive, asks "Explain this error", and sees how answers arrive.

LOOK:    Two worlds, both taken from the product and the brand.
         Product world = the real captures (dist/shots, made in a private headless desktop):
         wallpaper #0b1412, the editor, the SikaDive window, the pill, the recorded drawing test.
         Every product shot is filled by a capture pushed in 1.3-2x so 17 px UI text reads at
         >= 26 px (the recording is held at 1.3x). Nothing that looks like the product is drawn: overlays are a mint outline ring
         (3 px, radius 12-16 px) round a real control, a cursor, and text typed into the real
         prompt field (Ubuntu Light 17.5 px, the UI's own face and size).
         Brand world = full-bleed deep green for the title card, the schematic share card and the
         end card: #04342c on the share card, #01352d (the mark's own tile colour, three levels
         away) on the title and end cards so the mark's tile has no visible edge.
         Type: Ubuntu (the app's own face; files in assets/fonts, Ubuntu Font Licence) 700 for
         display, 500 for lines. Paper #f7f6f2 text, mint #00e0bd for one accent per card,
         teal #067a68 for outlines. The command chip is JetBrains Mono 700.
         Captions: one card, always in the same place. Solid #04342c, full 2 px outline #067a68,
         radius 22 px, shadow 0 16 px 40 px rgba(0,0,0,.5); left edge x = 192, bottom edge
         y = 972 (title-safe). Text Ubuntu 700 62 px (5.7 % of the frame height) in paper; the step
         number sits in a mint chip 66 x 66 px. Never a left-border accent anywhere.
         Where the dark window would run on under the caption (Ask, Settings, the first half of
         Help) the capture dissolves into the wallpaper colour from y = 765 down (an 86 px ramp),
         so the caption sits on a clean base; over the white editor there is no ramp.
         The schematic share card is drawn as outline pictograms on the brand ground and labelled
         "Illustration" so it cannot be read as a screenshot.

OBJECTS: the editor with forecast.py; the SikaDive window (sidebar Ask / Activity / Settings /
         Account / Help, usage card, Sign in button, prompt field, mic button); the pill bar;
         the recorded ink (cyan box, orange arrow, two labels, green underline); the cursor
         (white arrow, about 70 px tall on screen); one Esc keycap; the SikaDive mark (mark.png)
         beside the name set in Ubuntu 700.

MOTION:  camera = power2.inOut, 0.8-0.9 s per move, scale 1.0-2.0, one move per beat;
         the settings scroll = power1.inOut 2.4 s; arrivals = expo.out 0.35-0.55 s;
         exits = power2.in 0.16-0.2 s (shorter than entrances); rings scale 1.1 -> 1 in 0.35 s;
         cursor travel = power3.out 0.8-1.0 s, press = scale 0.86 for 3 frames;
         typing 0.065 s a character; caption card wipes in from the left in 0.35 s, text blurs
         8 px -> 0 in 0.25 s, then holds dead still.
         Seams: curtain lift (title -> desktop), iris from the click (Sign in -> share card),
         aperture growing from the picked tile (share card -> Ask), blur swap on the shared
         wallpaper (Ask -> recording), dip cut (recording -> pill), whip (pill -> settings),
         match cut on the click (Settings -> Help), curtain rise (Help -> end card).

SHOTS (film seconds; frame = s x 30):
  A  0.0-3.9    title  brand ground; mark + "SikaDive" on from frame 0; the tagline blurs in word
                by word; curtain lifts 3.35-3.85.
                reads: "The AI that sees your screen and draws the answer" (0.3-3.3)
  B  3.3-10.5   open   editor.png; the SikaDive window (crop of bar-ask.png) lands at its real
                place 4.4; push to 1.3x; move to the sidebar foot at 1.6x; ring on the real
                Sign in button 7.8; cursor clicks it 9.9 -> iris.
                captions: 1 "Open SikaDive" + command chip `sikadive` (3.9-7.0)
                          2 "Sign in once with your ChatGPT account" (7.1-10.25)
  C  9.9-14.3   connect schematic: two outline tiles "A window" / "Your whole screen" under the
                tag "Illustration - Connect opens your desktop's own share dialog"; cursor picks
                "A window" 13.25 -> the tile becomes the aperture.
                caption:  2 "Press Connect, then pick what to share" (10.4-13.9)
  D  13.6-18.9  ask    bar-ask.png at 1.7x, held; ring on the mic button 14.6, ring on the prompt
                16.3, "Explain this error" types into the real field 16.7-17.9.
                caption:  3 "Ask by voice, or type your question" (14.3-18.6)
  E  18.7-28.4  proof  the real recording ink-demo.mp4 at 1.3x, held, normal speed: box 19.35,
                arrow + label 20.97, underline + label 22.97, erase 24.98, clear 26.99.
                The demo's own banner at the top of the recording is above the frame.
                tag (top right, whole shot): "Real recording - SikaDive's offline drawing test"
                captions: 4 "The answer is drawn on your screen" (18.9-22.1)
                          4 "Over your apps. Click straight through." (22.2-25.25)
                          4 "The next answer replaces the last one" (25.35-28.35)
  F  28.4-32.9  pill   the window (bar-ask crop) folds into the real pill (bar-collapsed crop)
                28.9-29.5; push to 2x; cursor drags the pill onto the editor 31.1-32.1.
                caption:  5 "Shrink it to a pill. Drag it anywhere." (28.7-32.6)
  G  32.7-37.9  settings bar-settings.png at 1.55x; ring on Appearance 33.15; scroll down the real
                rows 34.0-36.4; ring on "Draw answers on screen / Answers stay on screen" 36.5;
                cursor clicks Help in the sidebar 37.8.
                caption:  6 "Settings in plain language" (33.1-37.75)
  H  37.9-45.0  control bar-help.png at 1.6x on "Staying in control"; ring on "Stop everything
                ... Esc Esc" 38.9; move down 41.3; rings on "Internet use" 42.1 and on the usage
                card ("Internet 0 KB - Nothing sent yet") 42.5.
                captions: 7 "Press [Esc] twice to stop everything" (38.3-41.3), the keycap dips
                            twice
                          7 "Nothing is sent until you connect" (41.45-44.45)
  I  44.5-49.4  end    brand ground rises 44.5-45.0; the mark lands, "SikaDive" wipes in beside
                it; "Free and open source for Linux and Windows";
                "github.com/AhmedSayedSk/sikadive"; "sikasio.com";
                "Works with OpenAI Skydive (unofficial) - MIT licence". All landed by 46.5, held
                to 49.4.
  Captions live in compositions/captions.html, on one captions track above every scene.

BANNED:  a dark void with small things floating in it; glow, bloom, neon, particles; purple or
         blue gradients; glass cards; three cards in a row; a title over a dimmed screenshot;
         everything fading and sliding up; click rings and pulsing loops; the logo docked in a
         corner; a left-border accent on anything; any drawn UI that could pass for a SikaDive
         screen (no fake "Live" conversation, no invented setting, no fake share dialog);
         any e-mail address, local path or real-desktop imagery (the Advanced panes show a config
         path, so they are not used); any wording that suggests an affiliation with OpenAI.

QA:      t=0.0  lockup readable, frame not empty        t=2.0  tagline complete
         t=4.9  window landed over the editor            t=9.0  ring + cursor on Sign in
         t=12.0 both tiles, tag says Illustration        t=17.9 "Explain this error" in the field
         t=21.5 box, arrow and label of the recording    t=24.0 underline + second label
         t=27.5 drawings cleared                         t=30.5 pill, 1.6x
         t=32.2 pill resting on the editor               t=33.5 Appearance rows legible
         t=37.0 Draw answers / Answers stay rows         t=39.5 Stop everything row + keycap
         t=43.0 Internet use row + usage card            t=47.5 end card fully landed
         Every caption inside x 192-1728, y 108-972 and clear of the control it talks about.
