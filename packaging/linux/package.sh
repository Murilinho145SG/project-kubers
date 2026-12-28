#!/bin/sh
# Packs a release build for Linux into dist/, for this computer's processor.
# Needs nfpm and appimagetool, and AppImage's runtime in APPIMAGE_RUNTIME.
#
#   packaging/linux/package.sh 0.1.0
set -eu
cd "$(dirname "$0")/../.."
version=${1:?usage: packaging/linux/package.sh X.Y.Z}
arch=$(uname -m)
case "$arch" in
  x86_64) debian=amd64 ;;
  aarch64) debian=arm64 ;;
  *) echo "there are no releases for $arch" >&2; exit 1 ;;
esac
mkdir -p dist
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

for package in deb:deb rpm:rpm archlinux:pacman; do
  echo "${package#*:}" > target/install-kind
  KUBERS_VERSION=$version KUBERS_ARCH=$debian \
    nfpm package -f packaging/linux/nfpm.yaml -p "${package%%:*}" -t dist/
done

app="$work/kubers.AppDir"
install -Dm755 target/release/kubers "$app/usr/bin/kubers"
install -Dm755 packaging/linux/AppRun "$app/AppRun"
install -Dm644 packaging/linux/kubers.desktop "$app/kubers.desktop"
install -Dm644 packaging/linux/kubers.png "$app/kubers.png"
install -Dm644 LICENSE "$app/usr/share/licenses/kubers/LICENSE"
install -Dm644 vendor/README.md "$app/usr/share/licenses/kubers/THIRD-PARTY.md"
# Without a runtime given, appimagetool would download one.
ARCH=$arch appimagetool --appimage-extract-and-run --no-appstream \
  --runtime-file "$APPIMAGE_RUNTIME" "$app" "dist/kubers-$version-$arch.AppImage"

folder="$work/kubers-$version"
install -Dm755 target/release/kubers "$folder/kubers"
install -Dm644 packaging/linux/kubers.desktop "$folder/kubers.desktop"
install -Dm644 packaging/linux/kubers.png "$folder/kubers.png"
install -Dm644 LICENSE "$folder/LICENSE"
install -Dm644 vendor/README.md "$folder/THIRD-PARTY.md"
echo archive > "$folder/install-kind"
tar -C "$work" --owner=0 --group=0 -czf "dist/kubers-$version-$arch-linux.tar.gz" "kubers-$version"

for file in dist/*; do
  if [ "$(stat -c %s "$file")" -lt 1000000 ]; then
    echo "$file is too small to have kubers in it" >&2
    exit 1
  fi
done
