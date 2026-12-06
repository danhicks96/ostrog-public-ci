#!/usr/bin/env bash
set -euo pipefail

# embed_pck=false (godot/export_presets.cfg), so Godot writes the game data as a separate
# ostrog.pck beside ostrog.exe. Requiring only the exe and the DLL would package and ship a
# build with no game data in it, so refuse before anything is copied or zipped unless the
# PCK is present, plausibly sized and starts with the Godot pack magic. This checks size
# and magic only: it does not parse the pack directory or inventory its contents.
# The fixed fields up through the file-base offset alone take 32 bytes.
PCK="$1"
if [ ! -f "$PCK" ] || [ ! -s "$PCK" ]; then
  echo "missing or empty separate pack data: $PCK (an embed_pck=false export must produce it)" >&2
  exit 1
fi
PCK_SIZE="$(wc -c < "$PCK" | tr -d '[:space:]')"
if [ "$PCK_SIZE" -lt 32 ]; then
  echo "pack data is implausibly small ($PCK_SIZE bytes): $PCK" >&2
  exit 1
fi
if [ "$(head -c 4 "$PCK")" != "GDPC" ]; then
  echo "pack data does not start with the Godot GDPC magic: $PCK" >&2
  exit 1
fi
