#!/usr/bin/env bash
# Writes docs/scene-format.md from the scene crate's own tables (rung V.9):
# the fields, their types and defaults (crates/scene/src/format.rs and the
# reader's tables), the bounds and the rules (crates/scene/src/validate.rs);
# and docs/limits.md from `involve limits`' table (crates/cli/src/limits.rs,
# rung M.4a), appending any new key to tests/limits_keys.txt (a key is never
# removed from it).  Fast-tier tests (crates/involve/tests/docs.rs, limits.rs)
# fail when a committed file is not what this writes, so run it after
# changing any of them.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$here"
INVOLVE_WRITE_DOCS=1 cargo test -q -p involve --test docs the_scene_format_reference_is_what_the_code_writes
INVOLVE_WRITE_DOCS=1 cargo test -q -p involve --test docs the_limits_reference_is_what_the_code_writes
INVOLVE_WRITE_DOCS=1 cargo test -q -p involve --test limits a_key_once_printed_is_never_renamed_or_dropped
echo "docs/scene-format.md, docs/limits.md and tests/limits_keys.txt written"
