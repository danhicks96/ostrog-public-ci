#!/usr/bin/env bash
# Build the two Linux rehearsal archives without reading any Windows build or update inputs.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

fail() { printf '%s\n' "$*" >&2; exit 1; }
[[ "$(uname -s)" == Linux && "$(uname -m)" == x86_64 ]] || fail "Linux packaging needs a Linux x86_64 host."
[[ "$#" -le 1 ]] || fail "Usage: tools/package_linux.sh [VERSION]"
VERSION="${1:-$(git rev-parse --short HEAD)}"
[[ "$VERSION" =~ ^[A-Za-z0-9][A-Za-z0-9._+-]*$ ]] || fail "Invalid Linux package version label."
BIN="${CARGO_TARGET_DIR:-$ROOT/target}/release"
[[ -s "$BIN/libhf_godot.so" ]] || fail "Build the native release hf-godot bridge first."
[[ -s "$BIN/hf-launcher" && -x "$BIN/hf-launcher" ]] || fail "Build the native release hf-launcher first."

OUT="${OSTROG_LINUX_RELEASE_ROOT:-$ROOT/releases}/linux"
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"
DEST="$OUT/$VERSION"
[[ ! -e "$DEST" && ! -L "$DEST" ]] || fail "Linux result already exists: $DEST"
stage="$(mktemp -d "$OUT/.stage.XXXXXX")"
trap 'rm -rf -- "$stage"' EXIT
NAME=ostrog-linux-x86_64
PORTABLE="$NAME-portable"
APP="$stage/tree/$NAME"
PORT="$stage/tree/$PORTABLE"
mkdir -p "$stage/project/bin/linux" "$stage/out" "$APP" "$PORT/app" "$PORT/data"

# Export from a disposable copy so a failed run cannot affect the live Godot project.
# Retain its imported fixture cache, but omit other target binaries and generated exports.
tar -C godot --exclude='./bin' --exclude='./target' --exclude='./.tools' \
  --exclude='./shots' --exclude='./soak' --exclude='./.godot/editor' \
  --exclude='./.godot/exported' -cf - . | tar -C "$stage/project" -xf -
cp "$BIN/libhf_godot.so" "$stage/project/bin/linux/libhf_godot.so"
strip --strip-debug "$stage/project/bin/linux/libhf_godot.so"
if ! timeout 900 "$ROOT/tools/godot" --headless --path "$stage/project" \
  --export-release Linux "$APP/ostrog.x86_64" > "$stage/export.log" 2>&1; then
  tail -n 40 "$stage/export.log" >&2
  fail "Linux export failed; see the export output above."
fi
[[ -s "$APP/ostrog.x86_64" && -x "$APP/ostrog.x86_64" ]] || fail "Linux export did not produce the executable."
[[ -s "$APP/libhf_godot.so" ]] || fail "Linux export did not produce the native bridge."
PCK="$APP/ostrog.pck"
[[ -f "$PCK" && -s "$PCK" ]] || fail "Linux export produced missing or empty sidecar pack data."
# Size and magic are a sanity check, not an inventory of the pack's contents.
size="$(wc -c < "$PCK")"
[[ "$size" -ge 32 ]] || fail "Linux sidecar pack is too short ($size bytes)."
magic="$(od -An -N4 -tx1 "$PCK" | tr -d '[:space:]')"
[[ "$magic" == 47445043 ]] || fail "Linux sidecar pack does not start with the Godot GDPC magic."

cp docs/REFERENCE.md "$APP/README.md"
printf '%s\n' "$VERSION" > "$APP/VERSION"
cp -a "$APP/." "$PORT/app/"
cp "$BIN/hf-launcher" "$PORT/ostrog-launcher"
cp "$APP/README.md" "$APP/VERSION" "$PORT/"
touch "$PORT/data/.keep"
# The installer handles Windows ZIPs, not Linux tarballs. No update URL goes into this package.
cat > "$PORT/launcher.toml" <<CONFIG
manifest_url = ""
public_key = "8b7bd93f1f380ead6e015c6f68d87a301fa4a21c55f29ecab1098d5957e4ae7f"
current_version = "$VERSION"
channel = "stable"
timeout_seconds = 10
check_enabled = false
deferred_until = 0
application_dir = "app"
user_data_dir = "data"
executable = "ostrog.x86_64"
CONFIG

# An intentional release baseline must cover what will actually be shipped, not
# just the build host or the launcher. Ordinary fixture rehearsals can omit it.
if [[ -n "${OSTROG_LINUX_GLIBC_MAX:-}" ]]; then
  python3 -I "$ROOT/tools/check_linux_glibc.py" "$OSTROG_LINUX_GLIBC_MAX" \
    "$APP/ostrog.x86_64" "$APP/libhf_godot.so" "$PORT/ostrog-launcher"
fi

tar -C "$stage/tree" -czf "$stage/out/$NAME.tar.gz" "$NAME"
tar -C "$stage/tree" -czf "$stage/out/$PORTABLE.tar.gz" "$PORTABLE"
(cd "$stage/out" && sha256sum "$NAME.tar.gz" "$PORTABLE.tar.gz" > SHA256SUMS)
# Linux results are versioned and immutable. Promote the complete set in one rename.
mv -T --no-clobber -- "$stage/out" "$DEST"
[[ ! -e "$stage/out" ]] || fail "Linux result already exists: $DEST"
printf 'PACKAGE LINUX OK %s\n' "$DEST"
