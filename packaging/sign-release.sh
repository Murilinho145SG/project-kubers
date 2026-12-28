#!/bin/sh
# Signs a release with kubers' release key and publishes it.
#
# The release workflow leaves each release a draft, which nobody's kubers sees.
# This runs where the secret key is, on the maintainer's computer: it makes sure
# that SHA256SUMS lists every file as GitHub has it, signs that list for this
# version, adds the signature and publishes.
#
#   packaging/sign-release.sh v0.1.0
#
# Needs gh, signed in, and minisign, which asks for the key's password. The key
# is ~/.minisign/kubers.key, unless KUBERS_RELEASE_KEY names another.
set -eu
cd "$(dirname "$0")/.."
tag=${1:?usage: packaging/sign-release.sh vX.Y.Z}
key=${KUBERS_RELEASE_KEY:-$HOME/.minisign/kubers.key}

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if [ "$(gh release view "$tag" --json isDraft --jq .isDraft)" != true ]; then
  echo "$tag is published already" >&2
  exit 1
fi
gh release download "$tag" --pattern SHA256SUMS --dir "$work"
gh release view "$tag" --json assets --jq '.assets[]
  | select(.name | startswith("SHA256SUMS") | not)
  | "\(.digest | ltrimstr("sha256:"))  \(.name)"' | LC_ALL=C sort -k2 > "$work/there"
LC_ALL=C sort -k2 "$work/SHA256SUMS" > "$work/listed"
if ! diff "$work/listed" "$work/there" >&2; then
  echo "SHA256SUMS does not list the files of $tag as GitHub has them" >&2
  exit 1
fi
echo "SHA256SUMS lists all $(wc -l < "$work/there") files of $tag."

minisign -S -s "$key" -m "$work/SHA256SUMS" -t "kubers ${tag#v}"
# With any other key, no kubers would believe it.
minisign -V -q -p crates/kubers-update/release.pub -m "$work/SHA256SUMS"
gh release upload "$tag" "$work/SHA256SUMS.minisig" --clobber
gh release edit "$tag" --draft=false --latest
echo "$tag is signed and published."
