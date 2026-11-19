#!/usr/bin/env bash
# The release body: one version's own section of CHANGELOG.md (rung E.5,
# 1.6.0; the owner's ruling after 1.5.0's publish job failed).
#
#   tools/release_notes.sh VERSION [CHANGELOG]     prints the section
#
# The section is the heading `## VERSION - ...` and every line up to the
# next `## ` heading (parse-changelog's rule, taiki-e's, which
# create-gh-release-action uses), trailing blank lines dropped.  CI's
# publish job sends it as the release's notes (`--notes-file`): 1.5.0's
# job sent the whole CHANGELOG, 132,359 characters, and GitHub refused it
# ("body is too long", HTTP 422, over its 125,000 characters).
#
# Refused by name, exit 65, nothing printed: no section for VERSION, a
# section with nothing under its heading, or one over LIMIT characters
# (UTF-8 characters, as GitHub counts them, not bytes).  The fast tier
# runs it on the workspace's version (crates/involve/tests/
# release_notes.rs), so the gate fails by name before a tag can.
set -euo pipefail
LIMIT=125000
if [ $# -lt 1 ] || [ $# -gt 2 ]; then
    echo "usage: tools/release_notes.sh VERSION [CHANGELOG]" >&2
    exit 64
fi
version="$1"
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
changelog="${2:-$here/CHANGELOG.md}"
if [ ! -r "$changelog" ]; then
    echo "release_notes.sh: $changelog: cannot be read" >&2
    exit 66
fi
# $(...) drops the trailing newlines, so the section's trailing blank
# lines go with them
section="$(awk -v v="$version" '
    BEGIN { head = "## " v " - " }
    /^## / { if (inside) exit; if (index($0, head) == 1) inside = 1 }
    inside { print }
' "$changelog")"
if [ -z "$section" ]; then
    echo "release_notes.sh: $changelog has no section \"## $version - ...\"" >&2
    exit 65
fi
# the lines under the heading, white space aside
if [ -z "$(printf '%s\n' "$section" | tail -n +2 | tr -d '[:space:]')" ]; then
    echo "release_notes.sh: the section for $version in $changelog is empty under its heading" >&2
    exit 65
fi
chars="$(printf '%s\n' "$section" | LC_ALL=C.UTF-8 wc -m | tr -d ' ')"
if [ "$chars" -gt "$LIMIT" ]; then
    echo "release_notes.sh: the section for $version is $chars characters, over GitHub's release body limit of $LIMIT" >&2
    exit 65
fi
printf '%s\n' "$section"
