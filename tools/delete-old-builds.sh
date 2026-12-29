#!/usr/bin/env bash
# Delete the stale dev builds (alpha, beta, rc) of a folder: the build given and the two dev builds before it
# stay, and so does every release. Only files named as a build are looked at: packing-<version>.exe or .7z.
# make-portable.sh runs it after each build.
#
#   bash tools/delete-old-builds.sh <folder> <version now>
set -euo pipefail

folder="$1"
now="$2"
kept_before=2

# Each dev build as "<version> <file name>", the oldest version first.
builds="$(ls -1 "$folder" \
  | sed -nE 's/^[Pp]acking-v?([0-9]+\.[0-9]+\.[0-9]+-(alpha|beta|rc)\.[0-9]+)\.(exe|7z)$/\1 &/p' \
  | sort -V)"
stale="$(cut -d' ' -f1 <<<"$builds" | uniq | { grep -vxF -e "$now" -e "" || true; } | head -n -"$kept_before")"

while read -r version file; do
  if [ -n "$version" ] && grep -qxF -- "$version" <<<"$stale"; then
    # A build that is running cannot be deleted; the next build tries again.
    rm -f -- "$folder/$file" && echo "    deleted the old $file" || echo "    $file is in use, kept"
  fi
done <<<"$builds"
