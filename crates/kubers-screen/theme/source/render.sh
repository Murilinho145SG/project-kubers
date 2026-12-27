#!/bin/sh
# Draws the images of the loading screen from the pages beside this file.
# They look right only with the font Poppins installed.
# render.sh <Chromium, or its headless shell> [more of its options]
cd "$(dirname "$0")" || exit
for page in logo:256,8192 name:512,128 bar:160,40 track:160,40; do
    "$@" --headless --allow-file-access-from-files --hide-scrollbars --window-size="${page#*:}" \
        --default-background-color=00000000 --screenshot="$PWD/../images/${page%:*}.png" "file://$PWD/${page%:*}.html"
done
