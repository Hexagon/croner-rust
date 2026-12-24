#!/usr/bin/env bash
# Writes the release notes for a tag to stdout: this version's section of CHANGELOG.md and a compare link.
#
#   .github/release-notes.sh v1.2.3 > notes.md
#
# Needs the tags (fetch-depth: 0). Fails when CHANGELOG.md has no section for the version.
set -euo pipefail

tag="${1:?usage: release-notes.sh <tag>}"
version="${tag#v}"
repo="${GITHUB_REPOSITORY:?set GITHUB_REPOSITORY to owner/name}"

# The section under "## 1.2.3" or "## [1.2.3] - <date>", up to the next "## ". GitHub shows every line break in
# release notes, so wrapped lines are joined.
notes=$(awk -v version="$version" '
  function flush() { if (line != "") print line; line = "" }
  { sub(/\r$/, "") }
  !fence && /^## / {
    if (on) exit
    name = $2; gsub(/[][]/, "", name)
    on = (name == version)
    next
  }
  !on { next }
  /^ *```/ { flush(); print; fence = !fence; next }
  fence { print; next }
  /^ *$/ { flush(); print ""; next }
  /^ *[-*+] / || /^#/ || /^ *[|>]/ || line == "" || line ~ /^#/ { flush(); line = $0; next }
  { sub(/^ +/, ""); line = line " " $0 }
  END { flush() }
' CHANGELOG.md | sed '/./,$!d')

if [ -z "$notes" ]; then
  echo "::error::CHANGELOG.md has no section for $version" >&2
  exit 1
fi
printf '%s\n' "$notes"

# The release before this one. A stable release is compared with the previous stable release.
tags=$(git tag --merged "$tag" --list 'v*' --sort=-v:refname | grep -vxF -- "$tag" || true)
case "$version" in *-*) ;; *) tags=$(printf '%s\n' "$tags" | grep -v -- - || true) ;; esac
previous=$(printf '%s\n' "$tags" | sed -n 1p)
if [ -n "$previous" ]; then
  printf '\n**Full Changelog**: https://github.com/%s/compare/%s...%s\n' "$repo" "$previous" "$tag"
fi
