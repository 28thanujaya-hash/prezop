#!/usr/bin/env bash
# Lock finished build files, because anyone signed in to GitHub can download a public repository's
# build artifacts. The public half of the key is build-lock-cert.pem; only the private half, which
# is kept off GitHub, opens the files:
#   openssl cms -decrypt -binary -inform DER -in FILE.locked -inkey private-key.pem -out FILE
# Usage: lock-build.sh <folder with the .msi and .zip files> <output folder>
set -euo pipefail
cert="$(dirname "$0")/build-lock-cert.pem"
in=$1
out=$2
mkdir -p "$out"
found=0
for f in "$in"/*.msi "$in"/*.zip; do
  [ -e "$f" ] || continue
  openssl cms -encrypt -binary -aes-256-gcm -outform DER -in "$f" -out "$out/$(basename "$f").locked" "$cert"
  found=$((found + 1))
done
[ "$found" -gt 0 ] || { echo "error: no build files in $in" >&2; exit 1; }
echo "locked $found files"
