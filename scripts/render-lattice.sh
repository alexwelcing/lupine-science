#!/bin/sh
# Optional offline render. The site serves the checked-in poster and silent loop.
# Use a C++17 compiler and FFmpeg with libx264. No dependency in the site build.
set -eu
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -f "$work/render" "$work/poster.jpg" "$work/loop.mp4"; rmdir "$work"' EXIT
mkdir -p public/media
c++ -std=c++17 -O3 scripts/render-lattice.cpp -o "$work/render"
"$work/render" 0 | ffmpeg -v error -f rawvideo -s 1440x900 -pix_fmt rgb24 -r 24 -i - \
    -an -frames:v 1 -q:v 6 "$work/poster.jpg"
# Give both sides of the loop boundary more bits to reduce the keyframe jump.
"$work/render" | ffmpeg -v error -f rawvideo -s 1440x900 -pix_fmt rgb24 -r 24 -i - \
  -an -vf scale=960:600 -pix_fmt yuv420p -c:v libx264 -preset slow -crf 29 \
  -g 96 -x264-params zones=0,5,b=1.5/278,287,b=1.7 -movflags +faststart "$work/loop.mp4"
test "$(ffprobe -v error -show_entries stream=nb_frames -of csv=p=0 "$work/loop.mp4")" = 288
mv "$work/poster.jpg" public/media/simulation-error-concept.jpg
mv "$work/loop.mp4" public/media/simulation-error-concept.mp4
