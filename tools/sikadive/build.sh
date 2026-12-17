#!/usr/bin/env bash
# Build SikaDive (this fork) in Docker, the way upstream CI does, then copy the
# binaries to dist/. Nothing is installed on the host.
#
#   tools/sikadive/build.sh          fmt + clippy + tests + release build
#   tools/sikadive/build.sh build    release build only
#   tools/sikadive/build.sh test     tests only
#
# Run the result with dist/sikadive (no arguments opens the window).
#
# The container is capped at 8 GB (MEMORY=…) so a heavy link can never freeze the
# desktop. Set MEMGUARD=/path/to/memguard.py to also run it under a host-side guard.
set -euo pipefail

ROOT="$(cd "$(dirname "$(readlink -f "$0")")/../.." && pwd)"
IMAGE=personal-sikadive-build
CARGO_VOL=personal-sikadive-cargo
TARGET_VOL=personal-sikadive-target
MEMORY="${MEMORY:-8g}"
WHAT="${1:-all}"
JOBS="${JOBS:-8}"

docker build -q -t "$IMAGE" -f "$ROOT/tools/sikadive/Dockerfile.build" "$ROOT/tools/sikadive" >/dev/null

# Named volumes start root-owned; hand them to the host user once.
for v in "$CARGO_VOL" "$TARGET_VOL"; do
  docker volume inspect "$v" >/dev/null 2>&1 || docker volume create "$v" >/dev/null
done
docker run --rm -v "$CARGO_VOL":/cargo -v "$TARGET_VOL":/target "$IMAGE" \
  sh -c "chown $(id -u):$(id -g) /cargo /target"

REL="--config profile.release.package.freefall.opt-level=0"
case "$WHAT" in
  all)   STEPS="cargo fmt --all --check && cargo clippy --release --locked --all-targets -- -D warnings && cargo test --release --locked $REL && cargo build --release --locked --bins" ;;
  build) STEPS="cargo build --release --locked --bins" ;;
  test)  STEPS="cargo test --release --locked $REL" ;;
  *) echo "usage: $0 [all|build|test]" >&2; exit 2 ;;
esac
if [ "$WHAT" != test ]; then
  # dist/sikadive is the command people run: the same program under its own name (it then
  # defaults to this desktop and opens the window). The engine keeps Freefall's file names.
  STEPS="$STEPS && mkdir -p dist && cp target/release/freefall target/release/freefall-rtc target/release/freefall-wayland dist/ && ln -sf freefall dist/sikadive"
fi

GUARD=()
if [ -n "${MEMGUARD:-}" ]; then
  GUARD=(python3 "$MEMGUARD" run --max 8G --)
fi

"${GUARD[@]}" docker run --rm \
  --name personal-sikadive-build-run \
  --memory "$MEMORY" --memory-swap "$MEMORY" \
  --user "$(id -u):$(id -g)" \
  -e HOME=/tmp/home -e CARGO_HOME=/cargo -e CARGO_TARGET_DIR=/src/target \
  -e CARGO_BUILD_JOBS="$JOBS" -e CI=true \
  -v "$ROOT":/src \
  -v "$CARGO_VOL":/cargo \
  -v "$TARGET_VOL":/src/target \
  "$IMAGE" \
  bash -c "set -e; ./scripts/prepare-deps.sh >/dev/null; $STEPS"
