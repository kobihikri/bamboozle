#!/bin/sh
# The film, cut from one take of each way. Runs inside the recorder machine:
#   sh ~/takes/edit.sh <tedious take> <fast take>
# Leaves out/film.mp4, out/demo-filament-import.webp and its poster.
# Studio's own loading is cut from both sides alike, so neither clock counts it.
set -eu
cd "$HOME/takes"
L=$1
R=$2
OUT=out
W=work
rm -rf "$W"
mkdir -p "$OUT" "$W"

BOLD=/usr/share/fonts/opentype/inter/Inter-SemiBold.otf
PLAIN=/usr/share/fonts/opentype/inter/Inter-Regular.otf
MONO=/usr/share/fonts/truetype/cascadia-code/CascadiaMono.ttf
INK=0x0d1117
PANEL=0x161b22
TEXT=0xe6edf3
QUIET=0x8b949e
GO=0x3fb950
ENC="-an -r 30 -c:v libx264 -preset fast -crf 12 -pix_fmt yuv420p"
FF="ffmpeg -loglevel error -y"

at() { awk -v id="$2" '$1 == id { print $2 }' "$1.shots.tsv"; }
calc() { awk "BEGIN { printf \"%.2f\", $* }"; }
length() { ffprobe -v error -show_entries format=duration -of csv=p=0 "$1"; }
words() { printf '%s' "$2" > "$W/$1.txt"; }

# part <take> <from> <to> <filter> <name>: one stretch of a take, filtered.
part() { $FF -ss "$2" -to "$3" -i "$1.mp4" -vf "$4" $ENC "$W/$5.mp4" < /dev/null; }

# joined <name> <part>...: parts end to end.
joined() {
  whole=$1
  shift
  : > "$W/$whole.lst"
  for piece in "$@"; do echo "file '$piece.mp4'" >> "$W/$whole.lst"; done
  $FF -f concat -safe 0 -i "$W/$whole.lst" -c copy "$W/$whole.mp4" < /dev/null
}

# pane <name> <label> <colour>: a header with a clock over the content, and
# under it the step being done, read from <name>.steps as from|to|text.
pane() {
  words "$1-label" "$2"
  chain="pad=928:836:0:80:color=$INK"
  chain="$chain,drawtext=fontfile=$BOLD:textfile=$W/$1-label.txt:fontsize=38:fontcolor=$3:x=4:y=22"
  chain="$chain,drawtext=fontfile=$MONO:text='%{eif\:floor(t/60)\:d}\:%{eif\:t-60*floor(t/60)\:d\:2}':fontsize=36:fontcolor=$TEXT:x=w-tw-4:y=24"
  count=0
  while IFS='|' read -r from to text; do
    count=$(( count + 1 ))
    words "$1-step$count" "$text"
    chain="$chain,drawtext=fontfile=$PLAIN:textfile=$W/$1-step$count.txt:fontsize=30:fontcolor=$TEXT:x=4:y=792:enable='between(t,$from,$to)'"
  done < "$W/$1.steps"
  $FF -i "$W/$1.mp4" -vf "$chain" $ENC "$W/$1-pane.mp4" < /dev/null
}

# card <name> <seconds> <large line> <small line>: two centred lines.
card() {
  words "$1-large" "$3"
  words "$1-small" "$4"
  $FF -f lavfi -i "color=c=$INK:s=1920x1080:r=30:d=$2" -vf \
    "drawtext=fontfile=$BOLD:textfile=$W/$1-large.txt:fontsize=64:fontcolor=$TEXT:x=(w-tw)/2:y=440,
     drawtext=fontfile=$PLAIN:textfile=$W/$1-small.txt:fontsize=36:fontcolor=$QUIET:x=(w-tw)/2:y=560" \
    $ENC "$W/$1.mp4" < /dev/null
}

# wide <take> <from> <to> <caption> <name>: the terminal alone, twice as fast.
wide() {
  words "$5-caption" "$4"
  part "$1" "$2" "$3" "crop=1800:900:80:80,pad=1920:1080:60:150:color=$INK,setpts=PTS/2,
    drawtext=fontfile=$BOLD:textfile=$W/$5-caption.txt:fontsize=44:fontcolor=$TEXT:x=(w-tw)/2:y=56" "$5"
}

# The stretch of Studio's loading that is cut: from a moment after its start
# to just before its Prepare tab is ready.
cut_from() { calc "$(at "$1" "$2a") + 2.5"; }
cut_to() { calc "$(at "$1" "$2b") - 0.5"; }

# --- by hand: the middle of the screen, where its windows stand -------------
WHOLE="crop=1280:960:320:60,scale=928:696:flags=lanczos"
L0=$(at "$L" L1)
part "$L" "$L0" "$(cut_from "$L" S1)" "$WHOLE" l1
part "$L" "$(cut_to "$L" S1)" "$(cut_from "$L" S2)" "$WHOLE" l2
part "$L" "$(cut_to "$L" S2)" "$(at "$L" C0)" "$WHOLE" l3
joined left l1 l2 l3
GAP1=$(calc "$(cut_to "$L" S1) - $(cut_from "$L" S1)")
GAP2=$(calc "$(cut_to "$L" S2) - $(cut_from "$L" S2)")
early() { calc "$(at "$L" "$1") - $L0"; }
late() { calc "$(at "$L" "$1") - $L0 - $GAP1"; }
LEND=$(calc "$(at "$L" C0) - $L0 - $GAP1 - $GAP2")
cat > "$W/left.steps" << EOF
0|$(early L2)|1  Open the vendor's preset site
$(early L2)|$(early L3)|2  Choose your slicer
$(early L3)|$(early L4)|3  Choose your printer
$(early L4)|$(early L5)|4  Find and tick each filament
$(early L5)|$(early L6)|5  Download, past two notices
$(early L6)|$(late L7)|6  Open Bambu Studio
$(late L7)|$(late L8)|7  File, Import, Import Configs
$(late L8)|$(late L9)|8  Point it at the download
$(late L9)|$LEND|9  Restart Studio and look
EOF
pane left "By hand" "$TEXT"

# --- with bamboozle: the terminal, then Studio, close up ---------------------
TERMINAL="crop=1280:960:90:70,scale=928:696:flags=lanczos"
NEAR="crop=960:720:320:180,scale=928:696:flags=lanczos"
R0=$(at "$R" R1)
part "$R" "$R0" "$(cut_from "$R" S1)" "$TERMINAL" r1
part "$R" "$(cut_to "$R" S1)" "$(at "$R" C1)" "$NEAR" r2
joined right r1 r2
GAP=$(calc "$(cut_to "$R" S1) - $(cut_from "$R" S1)")
soon() { calc "$(at "$R" "$1") - $R0"; }
REND=$(calc "$(at "$R" C1) - $R0 - $GAP")
cat > "$W/right.steps" << EOF
0|$(soon R2)|1  Run bamboozle
$(soon R2)|$(soon R3)|2  Tick the filaments
$(soon R3)|$(soon S1a)|3  Press Enter
$(soon S1a)|$REND|4  Open Bambu Studio and look
EOF
pane right "With bamboozle" "$GO"

# --- the race: both at twice the speed; once the fast way is done, the rest
# of the slow way at eight times -----------------------------------------------
DL=$(length "$W/left-pane.mp4")
DR=$(length "$W/right-pane.mp4")
HOLD=$(calc "($DL - $DR) / 8 + 2")
words race-title "Three Polymaker filaments into Bambu Studio"
$FF -i "$W/left-pane.mp4" -i "$W/right-pane.mp4" -filter_complex "
  [0:v]split[a][b];
  [a]trim=0:$DR,setpts=PTS/2[a2];
  [b]trim=$DR,setpts=(PTS-STARTPTS)/8,
     drawtext=fontfile=$BOLD:text='8x speed':fontsize=30:fontcolor=$QUIET:x=(w-tw)/2:y=28[b2];
  [a2][b2]concat=n=2:v=1,tpad=stop_mode=clone:stop_duration=2[left];
  [1:v]setpts=PTS/2,tpad=stop_mode=clone:stop_duration=$HOLD,
     drawtext=fontfile=$BOLD:text='Done':fontsize=38:fontcolor=$GO:x=(w-tw)/2:y=22:enable='gte(t,$DR/2)'[right];
  color=c=$INK:s=1920x1080:r=30,
     drawtext=fontfile=$BOLD:textfile=$W/race-title.txt:fontsize=44:fontcolor=$TEXT:x=(w-tw)/2:y=56[canvas];
  [canvas][left]overlay=24:150:shortest=1[half];
  [half][right]overlay=968:150[out]" -map "[out]" $ENC "$W/race.mp4" < /dev/null

# --- what each way leaves in Studio: the same vendor values -------------------
still() { $FF -ss "$2" -i "$1.mp4" -frames:v 1 -vf "crop=928:696:322:182" "$W/$3.png" < /dev/null; }
still "$L" "$(calc "$(length "$L.mp4") - 4")" by-hand
still "$R" "$(calc "$(at "$R" D1) - 3")" by-tool
words same-title "Either way: the vendor's own values"
words same-left "Imported by hand"
words same-right "Installed by bamboozle"
words same-foot "Same vendor, same flow ratio, same density. Nine steps, or four."
$FF -loop 1 -t 5 -i "$W/by-hand.png" -loop 1 -t 5 -i "$W/by-tool.png" \
  -f lavfi -i "color=c=$INK:s=1920x1080:r=30:d=5" -filter_complex "
  [2:v]drawtext=fontfile=$BOLD:textfile=$W/same-title.txt:fontsize=44:fontcolor=$TEXT:x=(w-tw)/2:y=56,
       drawtext=fontfile=$BOLD:textfile=$W/same-left.txt:fontsize=38:fontcolor=$TEXT:x=28:y=172,
       drawtext=fontfile=$BOLD:textfile=$W/same-right.txt:fontsize=38:fontcolor=$GO:x=972:y=172,
       drawtext=fontfile=$PLAIN:textfile=$W/same-foot.txt:fontsize=34:fontcolor=$TEXT:x=(w-tw)/2:y=968[bg];
  [bg][0:v]overlay=24:230[half];
  [half][1:v]overlay=968:230:shortest=1[out]" -map "[out]" $ENC "$W/same.mp4" < /dev/null

# --- the rest of the story ----------------------------------------------------
card opening 2.5 "Vendor filament profiles into Bambu Studio" "By hand, and with bamboozle"
wide "$R" "$(at "$R" A1)" "$R0" "Install it once, with one command" install
wide "$R" "$(at "$R" D2)" "$(calc "$(length "$R.mp4") - 0.5")" \
  "Changed your mind? Untick it and press Enter" untick
card closing 3.5 "bamboozle" "github.com/kobihikri/bamboozle"
joined film opening install race same untick closing

# --- what the README and the release carry ------------------------------------
$FF -i "$W/film.mp4" -an -c:v libx264 -preset slow -crf "${CRF:-26}" -pix_fmt yuv420p \
  -movflags +faststart "$OUT/film.mp4" < /dev/null
$FF -i "$W/film.mp4" -an -vf "fps=${FPS:-10},scale=960:540:flags=lanczos" -c:v libwebp_anim \
  -lossless 0 -q:v "${QUALITY:-50}" -compression_level 6 -loop 0 \
  "$OUT/demo-filament-import.webp" < /dev/null
$FF -ss "$(calc "$DR / 2 + 1")" -i "$W/race.mp4" -frames:v 1 -vf "scale=960:540:flags=lanczos" \
  "$W/poster.png" < /dev/null
convert "$W/poster.png" -colors 128 -strip "$OUT/demo-filament-import-poster.png"
echo "film: $(length "$OUT/film.mp4") s"
stat -c '%n %s' "$OUT"/*
