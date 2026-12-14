#!/bin/sh
# Records the catalog preview, asciiverse/beneath-a-typographic-sky.cast:
# 100x30 (hub/RECORDING.md), in Mosaic, sound off. The opening puzzle on
# the factory walkway, played with the mouse as a player would: the loose
# rung taken, the metal bar picked from the inventory bar, used on the
# door; the guard comes up the walkway and Foster gets out onto the ledge
# above Union City. A throwaway HOME keeps real saves and settings
# untouched.
#
# The clicks are cells counted from 1. At 100x30 the picture is 96
# columns wide from column 3, 30 rows high: game pixel x is about
# (col - 3) * 10 / 3, y about (row - 1) * 20 / 3 (to_game in
# src/term/app.rs). Hotspot positions come from `typosky walk` with a
# `hotspots` step. The wait after the rung is long on purpose: until Foster
# has finished, the inventory bar does not open.
#
#   cargo build --release && sh asciiverse/record-preview.sh
set -eu
cd "$(dirname "$0")/.."
hub=${HUB:-../../hub}
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
steps="w4"
steps="$steps;mmove,9,11;w1.2;mright,9,11;w11"                # use the rung
steps="$steps;mmove,51,1;w1.5;mmove,14,2;w1.5;mright,14,2;w1"  # the bar: metal bar
steps="$steps;mmove,86,9;w1;mright,86,9;w37"                    # on the door
HOME=$tmp XDG_DATA_HOME=$tmp/d XDG_STATE_HOME=$tmp/s XDG_CONFIG_HOME=$tmp/c \
  python3 "$hub/tools/castrec.py" asciiverse/beneath-a-typographic-sky.cast . \
  "$steps" -- ./target/release/typosky --skip-intro --mute
ls -la asciiverse/beneath-a-typographic-sky.cast
