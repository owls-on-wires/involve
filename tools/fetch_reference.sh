#!/usr/bin/env bash
# Downloads the reference set's release assets (tools/pack_reference.sh's
# archive, whole or in its numbered parts, and its .sha256) from the newest
# release that carries them, into DEST; prints that release's tag.  Exit 1,
# naming what is missing, when no release carries one (rung B.4 of 1.5.0:
# CI asked the latest release alone, which had none, and failed without
# saying why; the owner attaches the archive by hand, so a release
# without it is the usual case, not an error, until none has it).
#
#   tools/fetch_reference.sh DEST
#
# Then `tools/check_reference.sh --from DEST` joins, checks and unpacks it.
# Needs the GitHub CLI (`gh`) with read access to the repository (in CI,
# GH_TOKEN; elsewhere `gh auth login`), run inside the checkout or with
# GH_REPO naming the repository.
set -euo pipefail
dest="${1:-}"
[ -n "$dest" ] || { echo "usage: tools/fetch_reference.sh DEST" >&2; exit 64; }
command -v gh >/dev/null 2>&1 || { echo "the GitHub CLI (gh) is not on the PATH" >&2; exit 1; }
# the assets pack_reference.sh writes: the archive, its parts, its digest
assets='^involve-reference-[0-9a-f]{12}\.tar\.zst(\.part[0-9]{2}|\.sha256)?$'
# newest first by creation; drafts are not releases yet.  100 is GitHub's
# page: Involve has a few dozen releases
tags="$(gh release list --limit 100 --exclude-drafts --json tagName,createdAt \
    --jq 'sort_by(.createdAt) | reverse | .[].tagName')"
[ -n "$tags" ] || { echo "the repository has no release to fetch the reference set from" >&2; exit 1; }
looked=0
while IFS= read -r tag; do
    looked=$((looked + 1))
    # gh's own failure (the network, the token) stops the script under
    # set -e, with gh's message: only "no matching asset" moves on to the
    # next release (rung B.5 of 1.5.0; B.4's verifier, note 6: the two were
    # one `|| true`, so a failing call read as "none carries")
    all="$(gh release view "$tag" --json assets --jq '.assets[].name')"
    names="$(grep -E "$assets" <<<"$all" || true)"
    [ -n "$names" ] || continue
    args=()
    while IFS= read -r n; do args+=(--pattern "$n"); done <<<"$names"
    mkdir -p "$dest"
    gh release download "$tag" "${args[@]}" --dir "$dest" --clobber >&2
    echo "the reference set from $tag: $(paste -sd ' ' <<<"$names")" >&2
    echo "$tag"
    exit 0
done <<<"$tags"
echo "none of the $looked releases carries an involve-reference-*.tar.zst (tools/pack_reference.sh packs one; README, \"The reference set\", says how it reaches a release)" >&2
exit 1
