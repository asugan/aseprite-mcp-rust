#!/usr/bin/env bash
# Print the CHANGELOG.md notes for VERSION, without the heading.
#
# Usage: bash .github/scripts/release-notes.sh VERSION
set -euo pipefail

version=$1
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
printf '%s\n' "$notes"
