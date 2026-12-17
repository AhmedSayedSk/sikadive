#!/usr/bin/env bash
# Runs inside the personal-sikadive-shots container (see tools/sikadive/shots.sh).
#   Phase 1 — private Xvfb desktop: the SikaDive control bar over a demo editor.
#             (Sway keeps the bar's non-resizable window at its first 340x48 size.)
#   Phase 2 — private headless Sway desktop: the offline click-through ink demo,
#             recorded to /out/ink-demo.mp4 and sampled to /out/ink-*.png.
# Needs no account and sends nothing anywhere.
set -euo pipefail

export XDG_RUNTIME_DIR=/tmp/rt HOME=/tmp/home
mkdir -p "$XDG_RUNTIME_DIR" "$HOME" /out
chmod 700 "$XDG_RUNTIME_DIR"
log() { echo "[shots] $*"; }

# ---------- Phase 1: bar stills on X11 ----------
bar_phase() (
  export DISPLAY=:9 XDG_SESSION_TYPE=x11 XDG_CURRENT_DESKTOP=X
  unset WAYLAND_DISPLAY
  Xvfb :9 -screen 0 1920x1080x24 -nolisten tcp >/tmp/xvfb.log 2>&1 &
  for _ in $(seq 1 50); do xdpyinfo >/dev/null 2>&1 && break; sleep 0.2; done
  xcompmgr >/dev/null 2>&1 &
  feh --no-fehbg --bg-fill /tmp/shots/wallpaper.png

  mousepad /tmp/shots/forecast.py >/dev/null 2>&1 &
  sleep 3
  ED="$(xdotool search --sync --onlyvisible --class mousepad | head -1)"
  xdotool windowsize "$ED" 900 520 windowmove "$ED" 510 500

  # Centre the bar horizontally, 150 px from the top, once it has sized itself.
  place_bar() {
    local id w
    id="$(xdotool search --sync --onlyvisible --class freefall-bar | tail -1)"
    sleep "$1"
    w="$(xdotool getwindowgeometry "$id" | awk '/Geometry/ {split($2, g, "x"); print g[1]}')"
    xdotool windowmove "$id" $(( (1920 - w) / 2 )) 150
    sleep 1
  }

  SIKADIVE_BAR_EXPANDED=1 timeout 30 /dist/freefall --mode linux --bar >/tmp/bar.log 2>&1 &
  BAR=$!
  place_bar 6
  import -window root /out/bar-expanded.png
  log "bar-expanded"
  kill "$BAR" 2>/dev/null || true; wait "$BAR" 2>/dev/null || true

  timeout 30 /dist/freefall --mode linux --bar >/tmp/bar2.log 2>&1 &
  BAR=$!
  place_bar 5
  import -window root /out/bar-collapsed.png
  log "bar-collapsed"
  kill "$BAR" 2>/dev/null || true; wait "$BAR" 2>/dev/null || true

  pkill -x mousepad 2>/dev/null || true
  pkill -x xcompmgr 2>/dev/null || true
  pkill -x Xvfb 2>/dev/null || true
)

# ---------- Phase 2: ink demo on Wayland ----------
ink_phase() (
  sway -c /tmp/shots/sway.conf >/tmp/sway.log 2>&1 &
  for _ in $(seq 1 50); do [ -S "$XDG_RUNTIME_DIR/wayland-1" ] && break; sleep 0.2; done
  export WAYLAND_DISPLAY=wayland-1
  SWAYSOCK="$(ls "$XDG_RUNTIME_DIR"/sway-ipc.*.sock)"
  export SWAYSOCK

  mousepad /tmp/shots/forecast.py >/dev/null 2>&1 &
  sleep 3

  wf-recorder -y -f /out/ink-demo.mp4 >/tmp/rec.log 2>&1 &
  REC=$!
  sleep 1
  timeout 60 /dist/freefall --mode linux --demo --no-wake-word >/tmp/demo.log 2>&1 &
  DEMO=$!
  for i in 1 2 3 4 5 6 7 8; do sleep 1.2; grim "/out/ink-$i.png"; done
  log "ink stills"
  wait "$DEMO" 2>/dev/null || true
  sleep 1
  # wf-recorder finishes the file on SIGINT but can hang in teardown on a headless output.
  kill -INT "$REC" 2>/dev/null || true
  for _ in $(seq 1 50); do kill -0 "$REC" 2>/dev/null || break; sleep 0.1; done
  kill -KILL "$REC" 2>/dev/null || true; wait "$REC" 2>/dev/null || true
  log "ink-demo.mp4"
  swaymsg exit >/dev/null 2>&1 || true
)

bar_phase
ink_phase
log "done"
# Leave nothing behind (mousepad, dbus helpers), or dbus-run-session waits forever.
kill -TERM -1 2>/dev/null || true
