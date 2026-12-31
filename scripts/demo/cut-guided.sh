#!/bin/sh
# The README's films, cut from the takes of take-guided.sh. Runs inside the
# recorder machine:
#   sh cut-guided.sh <take> <film name>
# Leaves ~/film/cut/<film name>.mp4, .png (its poster) and .frames/, the
# pictures scripts/demo/pack-guided.sh makes the README's animation from.
# Nothing is sped up; Bambu Studio's own start is cut, and a card says so.
set -eu
TAKE=$1
FILM=$2
cd "$HOME/film"
CUT=cut
FONT=/usr/share/fonts/opentype/inter/Inter-SemiBold.otf
FF="ffmpeg -loglevel error -y"
ENC="-an -r 30 -c:v libx264 -preset slow -crf 16 -pix_fmt yuv420p"
mkdir -p "$CUT"
rm -rf "$CUT/$FILM.frames"
mkdir "$CUT/$FILM.frames"

LIST="$CUT/$FILM.lst"
echo "file '../out/$TAKE.mp4'" > "$LIST"
if [ -f "out/$TAKE-studio.mp4" ]; then
  # shellcheck disable=SC2086
  $FF -f lavfi -i "color=c=0x0d1117:s=1280x720:r=30:d=2" -vf \
    "drawtext=fontfile=$FONT:text='Then open Bambu Studio':fontsize=44:fontcolor=0xe6edf3:x=(w-tw)/2:y=(h-th)/2" \
    $ENC "$CUT/card.mp4" < /dev/null
  echo "file 'card.mp4'" >> "$LIST"
  echo "file '../out/$TAKE-studio.mp4'" >> "$LIST"
fi
# shellcheck disable=SC2086
$FF -f concat -safe 0 -i "$LIST" $ENC -movflags +faststart "$CUT/$FILM.mp4" < /dev/null
$FF -sseof -1 -i "$CUT/$FILM.mp4" -frames:v 1 -vf scale=960:-1 "$CUT/$FILM.png" < /dev/null
$FF -i "$CUT/$FILM.mp4" -vf "fps=5,scale=960:-1:flags=lanczos" \
  "$CUT/$FILM.frames/%04d.png" < /dev/null
