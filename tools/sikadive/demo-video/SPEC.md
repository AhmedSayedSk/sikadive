# SikaDive — product walkthrough film (README)

GOAL:    A first-time visitor of the GitHub README can say, after one silent viewing, how SikaDive
         is used: open it, sign in and connect, ask, read the answer drawn on the screen, shrink it
         to a pill, and stay in control.
OUTPUT:  HyperFrames, 1920 x 1080, 30 fps. Delivered as docs/media/sikadive-demo.mp4 (H.264
         yuv420p, +faststart), docs/images/sikadive-demo.webp (animated, 960 px wide) and
         docs/images/sikadive-demo-poster.webp (one still).
TIME:    49.8 s x 30 fps = 1494 frames. Silent on purpose: the README preview plays muted and the
         project holds no licensed music, so no bed, no effects, no voice.
STORY:   The owner's brief fixed the seven steps and their order, so no alternative storylines
         were written. One viewer, one task: a Python file with a typo on screen; the viewer opens
         SikaDive, asks "Explain this error", and sees how answers arrive.

LOOK:    Two worlds, both taken from the product: the "Candy blocks" interface.
         Product world = the real captures (dist/shots, made in a private headless desktop):
         wallpaper #0b1412, the editor, the cream SikaDive window (#fff6e9, ink #1e1b2e, a dark
         rail of icon tiles, the yellow hero tile, the dark tile with the main button), the pill,
         the recorded drawing test. Every product shot is a capture pushed in 1.1-2x (the recording
         is held at 1.3x). Nothing that looks like the product is drawn. The only overlays are:
         an outline ring round a real control (ink line with a yellow line outside it, 3-4 px each,
         so it shows on cream and on the dark tile alike), a cursor, the question typed into the
         real question box (Outfit Regular 16.5 px in ink, the UI's own face and size, over a
         white patch that covers the placeholder), and the caption cards.
         Brand world = the same palette, full frame, for the title card, the schematic share card
         and the end card: cream #fff6e9 ground, ink #1e1b2e text, and the tile colours yellow
         #ffd23f, coral #ff7a6b, mint #7ce0b5, blue #8ec1ff, violet #c4adff. The title is the
         yellow hero tile grown to the frame (1800 x 960, radius 64) on cream; the end card is
         cream with a yellow tile for the repository and an ink tile for the maker's site. Both
         carry four candy blocks (coral, mint, blue, violet) beside the lockup.
         Type: Outfit, the app's own face (assets/fonts, SIL OFL, licence text beside the files):
         ExtraBold 800 for display and captions, SemiBold 600 for lines and tags, Regular 400 for
         the footnote and the typed question. The command chip is JetBrains Mono 700.
         Captions: one card, always in the same place. An ink tile #1e1b2e with cream words,
         a full 3 px cream outline, radius 30 px, shadow 0 16 px 40 px rgba(11,20,18,.45); left edge
         x = 192, bottom edge y = 972 (title-safe). Text Outfit ExtraBold 62 px (5.7 % of the frame
         height). The step number sits in a 70 x 70 px candy tile: 1 yellow, 2 mint (the Sign in
         button), 3 coral (the microphone), 4 violet, 5 mint, 6 blue (the Settings tile), 7 yellow
         (the Help tile). Never a left-border accent anywhere.
         Where a long page would run on under the caption (Settings, Help) it dissolves into the
         window's own cream from y = 770 down (a 62 px ramp). The ramp is clipped to the window's
         inner edge and the clip travels with the camera, so it never lies over the wallpaper or
         the editor. Ask, Open and the pill shot have no ramp: they are framed so the caption
         covers the three code lines under the window, or lies on plain colour.
         The schematic share card is two candy tiles with ink pictograms, labelled "Illustration"
         so it cannot be read as a screenshot.

OBJECTS: the editor with forecast.py; the SikaDive window (rail: Ask / Activity / Settings /
         Account / Help, then shrink and close at its foot; yellow hero tile; dark tile with usage,
         the Sign in button and the coral microphone; three question tiles; the bottom bar with the
         question box, Draw on screen / Share audio / Wake word / Clear drawings and Send); the
         pill; the recorded ink (cyan box, orange arrow, two labels, green underline); the cursor
         (white arrow, about 70 px tall on screen); one Esc keycap; the SikaDive mark (mark.png)
         beside the name set in Outfit ExtraBold.

MOTION:  camera = power2.inOut, 0.8-0.85 s per move, scale 1.1-2.0, one move per beat (the opening
         push 1.1 -> 1.15 is power1.inOut over 2.6 s); the settings scroll = power1.inOut 2.4 s;
         arrivals = expo.out 0.35-0.55 s; exits = power2.in 0.14-0.2 s (shorter than entrances);
         rings scale 1.04-1.3 -> 1 in 0.3-0.35 s; cursor travel = power3.out 0.55-1.0 s,
         press = scale 0.86 for 3 frames; typing 0.065 s a character; caption card wipes in from
         the left in 0.35 s, text blurs 8 px -> 0 in 0.25 s, then holds dead still.
         Seams: curtain lift (title -> desktop), iris from the click (Sign in -> share card),
         aperture growing from the picked tile (share card -> Ask), blur swap on the shared
         wallpaper (Ask -> recording), dip cut (recording -> pill), whip (pill -> settings),
         match cut on the click (Settings -> Help), curtain rise (Help -> end card).

SHOTS (film seconds; frame = s x 30; stage = the 1920 x 1080 top of the capture desktop):
  A  0.0-3.9    title  yellow hero tile on cream; mark + "SikaDive" + four blocks on from frame 0;
                the tagline blurs in word by word, its last three words in an ink pill; curtain
                lifts 3.35-3.85.
                reads: "The AI that sees your screen and draws the answer" (0.3-3.3)
  B  3.3-10.5   open   wallpaper + editor-small.png at its captured place (510, 500); the SikaDive
                window (crop of bar-ask.png, 1066 x 692) lands at its real place (427, 150) 4.15;
                slow push 1.1 -> 1.15x on the whole window 4.1-6.7; move to the hero tile and the
                dark tile at 2x 6.9-7.7; ring on the real Sign in button 7.8; cursor clicks it
                9.9 -> iris.
                captions: 1 "Open SikaDive" + command chip `sikadive` (3.9-7.0)
                          2 "Sign in once with your ChatGPT account" (7.1-10.25)
  C  9.9-14.3   connect schematic: a blue tile "A window" and a violet tile "Your whole screen"
                under the tag "Illustration - Connect opens your desktop's own share dialog";
                cursor picks "A window" 13.25 -> the tile becomes the aperture.
                caption:  2 "Press Connect, then pick what to share" (10.4-13.9)
  D  13.6-18.9  ask    the window crop on the wallpaper at 1.7x, held: main button and microphone at
                the top, the bottom bar just above the caption; ring on the microphone 14.6, ring
                on the bottom bar 16.3, "Explain this error" types into the real question box
                16.7-17.9.
                caption:  3 "Ask by voice, or type your question" (14.3-18.6)
  E  18.7-28.4  proof  the real recording ink-demo.mp4 at 1.3x, held, normal speed: box 19.35,
                arrow + label 20.97, underline + label 22.98, two strokes erased 24.99, everything
                cleared 27.00. The demo's own banner at the top of the recording is above the frame.
                tag (top right, whole shot): "Real recording - SikaDive's offline drawing test"
                captions: 4 "The answer is drawn on your screen" (18.9-22.1)
                          4 "Over your apps. Click straight through." (22.2-25.25)
                          4 "Drawings can be erased or cleared" (25.35-28.35)
  F  28.4-33.3  pill   the whole window at 1.15x; the cursor presses the real shrink button at the
                foot of the rail (ring 28.6, press 29.1); the window folds into the real pill (crop
                of bar-collapsed.png) 29.2-29.8; push to 2x; cursor drags the pill onto the editor
                31.45-32.45.
                caption:  5 "Shrink it to a pill. Drag it anywhere." (28.7-33.0)
  G  33.1-38.3  settings bar-settings.png at 1.5x; ring on the Appearance card 33.55; scroll down
                the real rows 34.4-36.8; ring on "Draw answers on screen / Answers stay on screen"
                36.9; cursor clicks the Help tile of the rail 38.2.
                caption:  6 "Settings in plain language" (33.5-38.15)
  H  38.3-45.4  control bar-help.png at 1.6x on "Staying in control"; ring on "Stop everything
                ... Esc Esc" 39.3; push to 1.75x 41.7-42.5; ring on "Internet use" ("Nothing is
                sent until you connect ...") 42.5.
                captions: 7 "Press [Esc] twice to stop everything" (38.7-41.7), the keycap dips
                            twice
                          7 "Nothing is sent until you connect" (41.85-44.85)
  I  44.9-49.8  end    cream ground rises 44.9-45.4; the mark lands, "SikaDive" wipes in beside
                it, the four blocks pop on; "Free and open source for Linux and Windows";
                "github.com/AhmedSayedSk/sikadive" in a yellow tile; "sikasio.com" in an ink tile;
                "Works with OpenAI Skydive (unofficial) - MIT licence". All landed by 46.9, held
                to 49.8.
  Captions live in compositions/captions.html, on one captions track above every scene.

GEOMETRY (stage pixels, measured from the captures; re-measure if the UI moves):
         window 427-1492 x 150-841 (Ask), -1163 (Settings), -937 (Help); corner radius 30
         (the crops are clipped at 34 to drop the capture's dark anti-aliasing);
         rail 448-530; rail tiles x 461-517: Ask 254, Activity 322, Settings 389, Account 457,
         Help 524 (each 57 high); shrink button centre (489, 744), close (489, 794);
         hero tile 547-1148 x 171-419; dark tile 1163-1471 x 171-419; Sign in 1186-1383 x
         335-388; microphone 1394-1448 x 335-388; question tiles y 435-699;
         bottom bar 547-1471 x 714-780, placeholder text starts x 580, baseline y 752.5;
         pill 739-1180 x 150-245; editor (behind the window) 510-1410 x 500-1020, code lines
         under the window at y 902-965.
         Settings: Appearance card 547-1471 x 288-450; Draw answers + Answers stay rows y 800-932.
         Help: Stop everything row y 290-367; Internet use row y 526-623.

BANNED:  a dark void with small things floating in it; glow, bloom, neon, particles; purple or
         blue gradients; glass cards; three cards in a row; a title over a dimmed screenshot;
         everything fading and sliding up; click rings and pulsing loops; the logo docked in a
         corner; a left-border accent on anything; any drawn UI that could pass for a SikaDive
         screen (no fake "Live" conversation, no invented setting, no fake share dialog, no press
         tint painted on a real button); any e-mail address, local path or real-desktop imagery
         (the Advanced panes show a config path, so they are not used); any wording that suggests
         an affiliation with OpenAI; a caption that claims more than its footage shows.

QA:      t=0.0  lockup readable, frame not empty        t=2.0  tagline complete
         t=5.5  window landed over the editor            t=9.6  ring + cursor on Sign in
         t=12.0 both tiles, tag says Illustration        t=17.9 "Explain this error" in the box
         t=21.5 box, arrow and label of the recording    t=24.0 underline + second label
         t=27.5 drawings cleared                         t=29.0 ring + cursor on the shrink button
         t=31.0 pill at 2x, cursor on its logo           t=32.9 pill resting on the editor
         t=33.9 Appearance card ringed                   t=37.4 Draw answers / Answers stay rows
         t=40.0 Stop everything row + keycap             t=43.4 Internet use row ringed
         t=47.9 end card fully landed
         Every caption inside x 192-1728, y 108-972 and clear of the control it talks about.
