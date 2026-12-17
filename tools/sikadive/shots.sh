#!/usr/bin/env bash
# Take SikaDive README screenshots and the ink demo video in a private headless Sway
# desktop inside Docker. Uses the binaries in dist/ (run tools/sikadive/build.sh first).
# Output: dist/shots/ (stills + ink-demo.mp4). Nothing from the host desktop is captured.
set -euo pipefail

ROOT="$(cd "$(dirname "$(readlink -f "$0")")/../.." && pwd)"
IMAGE=personal-sikadive-shots
OUT="$ROOT/dist/shots"

[ -x "$ROOT/dist/freefall" ] || { echo "dist/freefall missing — run tools/sikadive/build.sh build" >&2; exit 1; }
docker image inspect personal-sikadive-build >/dev/null 2>&1 ||
  docker build -q -t personal-sikadive-build -f "$ROOT/tools/sikadive/Dockerfile.build" "$ROOT/tools/sikadive" >/dev/null
docker build -q --build-arg UID="$(id -u)" -t "$IMAGE" -f "$ROOT/tools/sikadive/Dockerfile.shots" "$ROOT/tools/sikadive" >/dev/null

mkdir -p "$OUT"
# Wallpaper: flat Sikasio ink with the mark, made once per run.
docker run --rm -v "$ROOT":/src:ro -v "$OUT":/out --user "$(id -u):$(id -g)" "$IMAGE" \
  magick -size 1920x1080 xc:'#0b1412' \( /src/branding/sikadive/icon-512.png -resize 160x160 \) \
  -gravity southeast -geometry +60+60 -composite /out/wallpaper.png

docker rm -f personal-sikadive-shots-run >/dev/null 2>&1 || true
docker run --rm --name personal-sikadive-shots-run \
  --memory 6g --memory-swap 6g \
  --user "$(id -u):$(id -g)" \
  -v "$ROOT/dist":/dist:ro \
  -v "$ROOT/tools/sikadive/shots":/shots-src:ro \
  -v "$OUT":/out \
  "$IMAGE" \
  bash -c 'mkdir -p /tmp/shots && cp /shots-src/* /tmp/shots/ && cp /out/wallpaper.png /tmp/shots/ &&
           { timeout -k 5 180 dbus-run-session -- bash /tmp/shots/run.sh || true; }'
ls "$OUT"
