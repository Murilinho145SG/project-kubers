#!/bin/sh
# Packs a release build for macOS into dist/, for this computer's processor.
#
#   packaging/macos/package.sh 0.1.0
set -eu
cd "$(dirname "$0")/../.."
version=${1:?usage: packaging/macos/package.sh X.Y.Z}
arch=$(uname -m)
[ "$arch" = arm64 ] && arch=aarch64
name="kubers-$version-$arch-macos"
mkdir -p dist
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

stage="$work/stage"
app="$stage/kubers.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
install -m755 target/release/kubers "$app/Contents/MacOS/kubers"
install -m644 LICENSE "$app/Contents/Resources/LICENSE"
install -m644 vendor/README.md "$app/Contents/Resources/THIRD-PARTY.md"
sed "s/VERSION/$version/g" packaging/macos/Info.plist > "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"
icons="$work/kubers.iconset"
mkdir "$icons"
for side in 16 32 128 256 512; do
  double=$((side * 2))
  sips -z "$side" "$side" packaging/macos/kubers.png --out "$icons/icon_${side}x${side}.png" > /dev/null
  sips -z "$double" "$double" packaging/macos/kubers.png --out "$icons/icon_${side}x${side}@2x.png" > /dev/null
done
iconutil -c icns "$icons" -o "$app/Contents/Resources/kubers.icns"
# Not with a certificate of Apple's, which costs money every year: macOS asks
# the player once whether to open it. Without any it would not run at all.
codesign --force --sign - "$app"
codesign --verify --strict "$app"

# What kubers brings itself up to date with. Without the copies of attributes
# that macOS would put beside the files.
COPYFILE_DISABLE=1 tar -C "$stage" -czf "dist/$name.tar.gz" kubers.app

# An installer. It must not go looking for another kubers.app to replace.
pkgbuild --analyze --root "$stage" "$work/parts.plist"
plutil -replace 0.BundleIsRelocatable -bool NO "$work/parts.plist"
pkgbuild --root "$stage" --component-plist "$work/parts.plist" \
  --scripts packaging/macos/scripts --install-location /Applications \
  --identifier io.github.kubersmc.kubers --version "$version" "$work/kubers.pkg"
productbuild --package "$work/kubers.pkg" "dist/$name.pkg"

# The app beside a link to where it goes.
ln -s /Applications "$stage/Applications"
# hdiutil guesses too little room at times.
megabytes=$(($(du -sm "$stage" | cut -f1) * 2 + 20))
hdiutil create -volname kubers -srcfolder "$stage" -size "${megabytes}m" -ov -format UDZO "dist/$name.dmg"

for file in dist/*; do
  if [ "$(stat -f %z "$file")" -lt 1000000 ]; then
    echo "$file is too small to have kubers in it" >&2
    exit 1
  fi
done
