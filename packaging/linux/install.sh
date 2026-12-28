#!/bin/sh
# Installs the newest kubers for this user alone, on any Linux:
#
#   curl -fsSL https://raw.githubusercontent.com/kubersmc/project-kubers/main/packaging/linux/install.sh | sh
#
# It goes into ~/.local, needs no administrator, and keeps itself up to date.
# To remove it again:
#
#   rm -r ~/.local/lib/kubers ~/.local/bin/kubers ~/.local/share/applications/kubers.desktop
#
# All of it is in a function, so that half a download does nothing.
set -eu

main() {
  repository=https://github.com/kubersmc/project-kubers
  # The same as crates/kubers-update/release.pub.
  key=RWQG9oJnE2JaeW/y1zNxTXOf5TcvD2nUMxX2kUJLDtY2IUq/7pnLJJLe
  arch=$(uname -m)
  case "$arch" in
    x86_64 | aarch64) ;;
    *) fail "there is no kubers for $arch" ;;
  esac
  [ "$(uname -s)" = Linux ] || fail "this is for Linux; see $repository/releases"
  [ "$(id -u)" -ne 0 ] || fail "run this as yourself, not as root"
  command -v curl > /dev/null || fail "curl is needed"

  # The address of the newest release ends with its version.
  page=$(curl -fsSLo /dev/null -w '%{url_effective}' "$repository/releases/latest")
  version=${page##*/v}
  case "$version" in
    *[!0-9A-Za-z.+-]* | '') fail "there is no release yet" ;;
  esac
  file="kubers-$version-$arch-linux.tar.gz"
  files="$repository/releases/download/v$version"

  work=$(mktemp -d)
  trap 'rm -rf "$work"' EXIT
  echo "Downloading kubers $version"
  curl -fL --progress-bar -o "$work/$file" "$files/$file"
  curl -fsSL -o "$work/SHA256SUMS" "$files/SHA256SUMS"
  if command -v minisign > /dev/null; then
    curl -fsSL -o "$work/SHA256SUMS.minisig" "$files/SHA256SUMS.minisig"
    minisign -V -q -P "$key" -m "$work/SHA256SUMS" || fail "the release is not signed by kubers"
  fi
  (cd "$work" && grep "  $file\$" SHA256SUMS | sha256sum -c --quiet -) \
    || fail "$file did not come through as it should"

  data="${XDG_DATA_HOME:-$HOME/.local/share}"
  mkdir -p "$HOME/.local/lib" "$HOME/.local/bin" "$data/applications"
  tar -C "$work" -xzf "$work/$file"
  place="$HOME/.local/lib/kubers"
  # Replaced at once, so that a kubers that is open goes on.
  rm -rf "$place.old"
  if [ -e "$place" ]; then mv "$place" "$place.old"; fi
  mv "$work/kubers-$version" "$place"
  rm -rf "$place.old"
  ln -sf "$place/kubers" "$HOME/.local/bin/kubers"
  sed -e "s|^Exec=.*|Exec=\"$place/kubers\"|" -e "s|^TryExec=.*|TryExec=$place/kubers|" \
    -e "s|^Icon=.*|Icon=$place/kubers.png|" "$place/kubers.desktop" > "$data/applications/kubers.desktop"

  echo "kubers $version is installed. Open it from your programs, or with $HOME/.local/bin/kubers"
}

fail() {
  echo "kubers: $*" >&2
  exit 1
}

main
