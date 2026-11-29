#!/bin/sh
# Every file a release ships is scanned by the organization's private-rule scanner before the
# tag, as `release create` scans it at publication (AGENTS.md § "Release", step 2).
#
#   release-scan.sh <directory>
#
# Each .tar.gz and .zip of <directory> is unpacked under target/release-scan, and
# `b10x-gates scan-text` reads every regular file in it. An archive is not scanned as it is:
# its compressed bytes are not what ships. B10X_GATES names the scanner (default
# `b10x-gates`); its policy comes from the environment, as for every gates command.
#
# Exit 0: every file of every archive scans clean, one line per archive. Exit 1: no archive in
# <directory>, an archive that does not unpack, or a file that breaks a rule; the scanner's
# lines name the archive and the file, never the matched text.
set -eu

[ $# -eq 1 ] || { echo "usage: release-scan.sh <directory>" >&2; exit 1; }
directory=$1
[ -d "$directory" ] || { echo "release-scan: $directory is no directory" >&2; exit 1; }

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(CDPATH= cd -- "$here/.." && pwd)
scanner=${B10X_GATES:-b10x-gates}

mkdir -p "$root/target"
work=$(mktemp -d "$root/target/release-scan.XXXXXX")
trap 'rm -rf "$work"' EXIT

count=0
failed=0
for archive in "$directory"/*.tar.gz "$directory"/*.zip; do
  [ -f "$archive" ] || continue
  count=$((count + 1))
  name=$(basename "$archive")
  out=$work/$count
  mkdir "$out"
  case "$name" in
    *.tar.gz) tar -xzf "$archive" -C "$out" ;;
    *.zip) unzip -q "$archive" -d "$out" ;;
  esac || { echo "release-scan: $name does not unpack" >&2; failed=1; continue; }
  files=$(find "$out" -type f | LC_ALL=C sort)
  [ -n "$files" ] || { echo "release-scan: $name holds no file" >&2; failed=1; continue; }
  # shellcheck disable=SC2086
  if (cd "$out" && "$scanner" scan-text --repo "$root" $(printf '%s\n' "$files" | sed "s|^$out/||")) > "$work/scan" 2>&1; then
    echo "release-scan: $name: $(printf '%s\n' "$files" | wc -l | tr -d ' ') file(s) clean"
  else
    sed "s|^|release-scan: $name: |" "$work/scan" >&2
    failed=1
  fi
done

[ "$count" -gt 0 ] || { echo "release-scan: no .tar.gz or .zip in $directory" >&2; exit 1; }
exit "$failed"
