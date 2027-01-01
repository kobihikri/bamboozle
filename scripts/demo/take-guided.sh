#!/bin/sh
# One film of the guided screen for one use case, recorded inside the
# recorder machine from a home folder made for it:
#   sh take-guided.sh <polymaker|sizes|remove|esun|bring|dry-run>
# Leaves ~/film/out/<case>.mp4 (the terminal), and for the cases that end in
# Bambu Studio ~/film/out/<case>-studio.mp4 (its filament list). Only the
# frame the window stands in is recorded.
#
# The home folder holds a copy of the machine's Studio folder without what
# an earlier bamboozle installed; the original is only read. The pauses give a
# viewer time to read; whether a take did its work is read from its audit
# file, not from how long it took.
set -eu
export DISPLAY=:1 LC_ALL=C.UTF-8
CASE=$1
STAGE="$HOME/film"
MADE="$STAGE/home"
OUT="$STAGE/out"
STUDIO="$HOME/apps/BambuStudio.AppImage"
CONFIG="$HOME/.config/BambuStudio"
PACKAGE="$HOME/Downloads/Bambu_Lab.zip"
TITLE=bamboozle-film
FRAME="-video_size 1280x720 -i :1+320,180"

# laid: a fresh home for this film.
laid() {
  rm -rf "$MADE"
  mkdir -p "$MADE/.config" "$MADE/Downloads" "$MADE/from-esun" "$OUT"
  cp -a "$CONFIG" "$MADE/.config/BambuStudio"
  rm -rf "$MADE/.config/BambuStudio/bamboozle" \
    "$MADE/.config/BambuStudio/user/default/filament/base"
  case "$CASE" in
    bring) cp "$PACKAGE" "$MADE/from-esun/" ;;
    remove) installed ;;
  esac
}

# installed: two filaments that stand in Studio before the film begins. The
# record of adding them is not the film's.
installed() {
  HOME="$MADE" "$STAGE/bamboozle" --plain --yes --nozzle 0.4 \
    --add 'PolyTerra PLA' --add 'PolyLite PETG' > "$STAGE/installed.log"
  rm -f "$MADE"/.config/bamboozle-audits/*.jsonl
}

rolling() { # <name>
  # shellcheck disable=SC2086
  ffmpeg -loglevel error -y -f x11grab -framerate 30 $FRAME -c:v libx264 \
    -preset ultrafast -crf 12 -pix_fmt yuv420p "$OUT/$1.mp4" < /dev/null &
  CAMERA=$!
  sleep 1
}

cut() {
  sleep 2
  kill -INT "$CAMERA"
  wait "$CAMERA" || :
}

# opened: a terminal that fills the frame, with a plain prompt.
opened() {
  env HOME="$MADE" PATH="$STAGE:$PATH" PS1='$ ' xterm -u8 -T "$TITLE" \
    -fa 'Cascadia Mono' -fs 17 -geometry 88x24+320+180 -b 24 -bw 0 \
    -bg '#0d1117' -fg '#e6edf3' -e sh > /dev/null 2>&1 < /dev/null &
  TERMINAL=$!
  WINDOW=$(xdotool search --sync --onlyvisible --name "$TITLE" | sed -n 1p)
  wmctrl -r "$TITLE" -b add,undecorated
  xdotool windowmove "$WINDOW" 320 180
  xdotool windowactivate "$WINDOW"
  sleep 1
}

say() { xdotool type --window "$WINDOW" --delay 70 "$1"; sleep 0.6; }
key() { xdotool key --window "$WINDOW" "$1"; sleep "${2:-1}"; }
ran() { say "$1"; key Return "${2:-4}"; }

# found <text>: find by typing; the matches stay, the cursor on the first.
found() {
  key slash 0.5
  say "$1"
  key Return 1
}

# opened_at <maker's place>: in from Home through Filaments and Import to a
# maker's filaments: the first maker, or the one a row below.
opened_at() {
  key Right 1.2
  key Right 1.5
  case "$1" in
    first) key Right 3 ;;
    second)
      key Down 1.5
      key Right 3 ;;
  esac
}

# agreed: review, go ahead, and read the result.
agreed() {
  key Return 2.5
  key Return 4
}

# shown: Studio on that same home, its filament list open. Studio often
# crashes as it starts on this machine, with or without bamboozle's
# filaments (docs/acceptance/guided-screen.md), so it is started again
# until its window stands.
shown() {
  tries=0
  until wmctrl -l | grep -q Untitled; do
    tries=$((tries + 1))
    [ "$tries" -lt 40 ] || { echo "Studio did not start" >&2; exit 1; }
    HOME="$MADE" timeout 300 dbus-run-session "$STUDIO" \
      > "$STAGE/studio.log" 2>&1 < /dev/null &
    STARTED=$!
    while kill -0 "$STARTED" 2> /dev/null; do
      if wmctrl -l | grep -q Untitled; then break; fi
      sleep 1
    done
  done
  sleep 12
  xdotool mousemove 450 228 click 1
  sleep 6
  rolling "$CASE-studio"
  xdotool mousemove 445 653
  sleep 0.6
  xdotool click 1
  sleep 1.5
  xdotool mousemove 440 710
  sleep 0.5
  xdotool mousemove 450 716
  sleep 3
  cut
  xdotool mousemove 1250 850 click 1
  xdotool mousemove 1250 840 click 1
  wmctrl -c Untitled
  wait "$STARTED" || :
}

laid
opened
rolling "$CASE"
case "$CASE" in
  polymaker)
    ran bamboozle 2
    opened_at first
    found polyterra
    key space 1.5
    agreed ;;
  sizes)
    ran bamboozle 2
    opened_at first
    found polyterra
    key Right 2
    key Down 0.8
    key space 1
    key Down 0.8
    key space 1.5
    key Left 2
    agreed ;;
  remove)
    ran bamboozle 2
    key Right 1.2
    key Down 1
    key Right 2
    key space 1.5
    agreed ;;
  esun)
    ran bamboozle 2
    opened_at second
    found petg
    key space 1.5
    agreed ;;
  bring)
    ran 'bamboozle --downloads ~/from-esun' 2
    opened_at second
    found petg
    key space 1.5
    agreed ;;
  dry-run)
    ran 'bamboozle --dry-run' 2
    opened_at first
    found polyterra
    key space 1.5
    agreed ;;
esac
cut
kill "$TERMINAL"
case "$CASE" in
  polymaker | esun) shown ;;
esac
cat "$MADE"/.config/bamboozle-audits/*.jsonl > "$OUT/$CASE.audit.jsonl"
planned=$(grep -c '"operation":"apply"' "$OUT/$CASE.audit.jsonl" || :)
refused=$(grep -c '"outcome":"refused"' "$OUT/$CASE.audit.jsonl" || :)
echo "$CASE: $planned written, $refused refused"
