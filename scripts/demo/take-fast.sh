#!/bin/sh
# The fast way, recorded: install, run, tick three, Enter, see them in Studio.
# Runs inside the recorder machine from the staged state.
#   sh ~/takes/take-fast.sh <take name>
set -eu
. "$(dirname "$0")/lib.sh"
INSTALL='curl -fsSL https://raw.githubusercontent.com/kobihikri/bamboozle/main/install.sh | sh'

# Rows of the checkbox screen, counted as key presses from the row before:
# PolyLite PLA is row 30, PolyMax PETG row 41, PolyTerra PLA row 45.
tick_three() {
  keys 29 Down; sleep 0.6; xdotool key space; sleep 0.8
  keys 11 Down; sleep 0.6; xdotool key space; sleep 0.8
  keys 4 Down;  sleep 0.6; xdotool key space; sleep 1.2
}

install_it() {
  say "$INSTALL"; sleep 0.8; xdotool key Return
  until [ -x "$HOME/.local/bin/bamboozle" ]; do sleep 0.3; done
  sleep 2.5
}

run_it() {
  say 'clear'; xdotool key Return; sleep 0.6
  say 'bamboozle'; sleep 0.6; xdotool key Return
  sleep 3
}

# Open Studio on the Prepare tab of a new project and show its filament list.
show_in_studio() {
  xdotool search --name Terminal windowminimize
  studio
  filament_list
}

# Back in the terminal: untick one filament and apply, which removes it.
change_mind() {
  quit_studio
  xdotool search --name Terminal windowactivate
  sleep 1
  shot D2
  run_it
  keys 29 Down; sleep 0.6; xdotool key space; sleep 1
  xdotool key Return
  sleep 4
}

begin "${1:-fast}"
terminal
sleep 1

# shot A1: the install, one command
shot A1
install_it

# shot R1: run it; the checkbox screen opens
shot R1
run_it

# shot R2: tick the three filaments
shot R2
tick_three

# shot R3: Enter; three installed lines; open Studio and see them listed
shot R3
xdotool key Return
sleep 5
show_in_studio

# shot C1: what the installed filament looks like in Studio
shot C1
filament_settings 640
wmctrl -c "Filament settings"
sleep 1.5

# shot D1: change your mind; untick to remove
shot D1
change_mind

finish
