#!/bin/sh
# Shared moves for the demo takes: recording, shot log, pointer, keys, waits.
# Sourced by take-fast.sh and take-tedious.sh inside the recorder machine.
export DISPLAY=:1
TAKES="$HOME/takes"
STUDIO="$HOME/apps/BambuStudio.AppImage"

now() { date +%s.%N; }

# begin <name>: start recording the whole screen and the shot log.
begin() {
  NAME=$1
  mkdir -p "$TAKES"
  : > "$TAKES/$NAME.shots.tsv"
  ffmpeg -loglevel error -y -f x11grab -framerate 30 -video_size 1920x1080 \
    -i :1 -c:v libx264 -preset ultrafast -crf 14 -pix_fmt yuv420p \
    "$TAKES/$NAME.mp4" > "$TAKES/$NAME.log" 2>&1 < /dev/null &
  RECORDER=$!
  sleep 2
  START=$(now)
}

# finish: hold the last picture, then end the recording cleanly.
finish() {
  sleep 3
  kill -INT "$RECORDER"
  wait "$RECORDER"
}

# shot <id>: log when a screenplay shot starts, in seconds from the start.
shot() {
  awk -v id="$1" -v a="$START" -v b="$(now)" \
    'BEGIN { printf "%s\t%.2f\n", id, b - a }' >> "$TAKES/$NAME.shots.tsv"
}

# glide <x> <y>: move the pointer there in a straight, unhurried line.
glide() {
  eval "$(xdotool getmouselocation --shell)"
  for step in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20; do
    xdotool mousemove $(( X + ($1 - X) * step / 20 )) $(( Y + ($2 - Y) * step / 20 ))
    sleep 0.03
  done
}

# press <x> <y>: glide, pause, click, pause.
press() {
  glide "$1" "$2"
  sleep 0.4
  xdotool click 1
  sleep 0.4
}

# say <text>: type at a readable pace.
say() { xdotool type --delay 55 "$1"; }

# keys <count> <key>: the same key, count times, at a visible pace.
keys() { xdotool key --repeat "$1" --repeat-delay 70 "$2"; }

# await <window title>: wait until a window with that title exists.
await() {
  tries=0
  until xdotool search --name "$1" > /dev/null 2>&1; do
    tries=$(( tries + 1 ))
    [ "$tries" -lt 120 ] || { echo "no window named $1" >&2; exit 1; }
    sleep 0.5
  done
}

# gone <process pattern>: wait until no such process is left.
gone() {
  while pgrep -f "$1" > /dev/null; do sleep 0.5; done
}

# framed <window title>: put that window at 1280x720 in the middle.
framed() {
  wmctrl -r "$1" -b remove,maximized_vert,maximized_horz
  wmctrl -r "$1" -e 0,320,180,1280,720
  sleep 1
}

# terminal: open the take's terminal in large type at a known place, and
# wait for it.
terminal() {
  xterm -fs 28 -geometry 90x22 > /dev/null 2>&1 < /dev/null &
  await Terminal
  wmctrl -r Terminal -e 0,160,120,-1,-1
  sleep 1
}

# studio: start Bambu Studio detached, frame it, open its Prepare tab. The
# start and the moment the tab is ready are logged, so the edit can cut the
# loading between them.
# Positions below are screen pixels with Studio framed at 1280x720.
studio() {
  STUDIOS=$(( ${STUDIOS:-0} + 1 ))
  shot "S${STUDIOS}a"
  setsid dbus-launch "$STUDIO" > /tmp/studio.log 2>&1 < /dev/null &
  await Untitled
  sleep 4
  framed Untitled
  sleep 9
  press 450 228
  sleep 4
  shot "S${STUDIOS}b"
}

# quit_studio: File, Quit, and wait until it has gone.
quit_studio() {
  press 355 194
  sleep 0.8
  press 362 474
  gone bambu-studio
  sleep 1
}

# filament_list: open the project filament's menu and its Custom group.
filament_list() {
  press 457 651
  sleep 1
  glide 409 716
  sleep 0.5
  glide 540 716
  sleep 2.5
}

# filament_settings [x]: choose the first Custom filament, whose name stands
# at that x (the list is as wide as its longest name), and open its settings.
filament_settings() {
  press "${1:-737}" 716
  sleep 1.5
  press 549 652
  sleep 1.8
  press 584 690
  sleep 1.5
  xdotool search --name 'Filament settings' > /dev/null 2>&1 || xdotool key Return
  await 'Filament settings'
  sleep 1
  framed 'Filament settings'
  sleep 4
}
