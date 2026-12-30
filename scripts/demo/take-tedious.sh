#!/bin/sh
# The tedious way, recorded: the vendor's site, a download, an unpack, and
# Bambu Studio's own import. Runs inside the recorder machine from the staged
# state. Positions are screen pixels with each window framed at 1280x720.
#   sh ~/takes/take-tedious.sh <take name>
set -eu
. "$(dirname "$0")/lib.sh"
SITE=presets.polymaker.com
ARCHIVE="$HOME/Downloads/polymaker-presets-3.zip"

# wheel <x> <y> <clicks>: scroll down over that point.
wheel() {
  xdotool mousemove "$1" "$2"
  xdotool click --repeat "$3" --delay 250 5
  sleep 1
}

open_site() {
  firefox --new-window about:blank > /dev/null 2>&1 < /dev/null &
  await 'Mozilla Firefox'
  sleep 6
  framed Firefox
  xdotool key ctrl+l
  say "$SITE"; sleep 0.5; xdotool key Return
  sleep 10
  press 1094 486
}

pick_slicer() {
  press 509 735
  sleep 1
  press 399 775
  sleep 3
}

pick_printer() {
  wheel 960 700 4
  press 1368 380
  sleep 1
  press 1192 533
  sleep 3
}

# PolyLite PLA, PolyMax PETG, PolyTerra PLA: scroll the table, tick each.
tick_three() {
  wheel 960 640 11; press 378 753
  wheel 960 640 5;  press 378 736
  wheel 960 640 2;  press 378 708
  sleep 1
}

download() {
  press 1262 466
  sleep 2.5
  press 1141 704
  sleep 2.5
  press 1141 672
  until [ -f "$ARCHIVE" ]; do sleep 0.3; done
  sleep 3
}

unpack() {
  xdotool search --name 'Mozilla Firefox' windowminimize
  terminal
  say 'cd Downloads && unzip polymaker-presets-3.zip'; sleep 0.6
  xdotool key Return
  sleep 3
}

open_import() {
  xdotool search --name Terminal windowminimize
  studio
  press 355 194
  sleep 0.8
  press 370 373
  glide 690 373
  press 710 398
  await 'Select profile to load'
  sleep 1.5
}

choose_files() {
  press 750 210
  xdotool keydown shift; press 750 258; xdotool keyup shift
  press 1460 926
  await 'Import result'
  sleep 2.5
  press 1215 580
  sleep 1
}

begin "${1:-tedious}"
sleep 1

# shot L1: open the vendor's preset site
shot L1
open_site

# shot L2: pick your slicer
shot L2
pick_slicer

# shot L3: pick your printer
shot L3
pick_printer

# shot L4: find and tick each filament
shot L4
tick_three

# shot L5: download, through the site's two notices
shot L5
download

# shot L6: unpack the archive
shot L6
unpack

# shot L7: open Studio's own import
shot L7
open_import

# shot L8: choose the three files; Studio reports the result
shot L8
choose_files

# shot L9: restart Studio, as the vendor's notice asks, and find the filaments
shot L9
quit_studio
studio
filament_list

# shot C0: what the hand-imported filament looks like in Studio
shot C0
filament_settings

finish
