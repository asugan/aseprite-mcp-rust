#!/usr/bin/env bash
# Print the CHANGELOG.md notes for VERSION, without the heading.
#
# Usage: bash .github/scripts/release-notes.sh VERSION [LINK_BASE]
#
# With LINK_BASE, such as https://github.com/OWNER/REPO/blob/v1.2.3, relative links like
# [tools](docs/tools.md) become LINK_BASE/docs/tools.md, so they work on the release page.
# Relative images get ?raw=true so GitHub serves the file instead of its page.
# Links with a scheme (https:, mailto:), anchors (#...) and root paths (/...) stay as they are.
set -euo pipefail

version=$1
base=${2:-}
notes=$(awk -v heading="## [$version]" '
  index($0, heading) == 1 { found = 1; next }
  found && /^## / { exit }
  found && !started && /^[[:space:]]*$/ { next }
  found { started = 1; print }
' CHANGELOG.md)

if [ -z "$(printf '%s' "$notes" | tr -d '[:space:]')" ]; then
  echo "CHANGELOG.md has no notes under '## [$version]'" >&2
  exit 1
fi
if [ -n "$base" ]; then
  case $base in
    *'#'* | *'&'* | *\\*) echo "LINK_BASE must not contain #, & or a backslash" >&2; exit 1 ;;
  esac
  base=${base%/}
  notes=$(printf '%s\n' "$notes" | sed -E \
    -e "s#!\[([^]]*)\]\(([^)#:/][^):]*)\)#![\1](${base}/\2?raw=true)#g" \
    -e "s#\]\(([^)#:/][^):]*)\)#](${base}/\1)#g")
fi
printf '%s\n' "$notes"
