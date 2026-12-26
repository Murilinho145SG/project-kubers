#!/bin/sh
# Draws the images of the README from the pages beside this file.
# They look right only with the fonts Poppins and JetBrains Mono installed.
# render.sh <Chromium, or its headless shell> [more of its options]
cd "$(dirname "$0")" || exit
for page in banner.jpg:1600,600 together.jpg:1600,900 layers.png:1600,680 crash.png:1600,680; do
    "$@" --headless --allow-file-access-from-files --hide-scrollbars --window-size="${page#*:}" \
        --screenshot="$PWD/../${page%:*}" "file://$PWD/${page%.*}.html"
done
