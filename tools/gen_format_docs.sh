#!/usr/bin/env bash
# Writes docs/scene-format.md from the scene crate's own tables (rung V.9):
# the fields, their types and defaults (crates/scene/src/format.rs and the
# reader's tables), the bounds and the rules (crates/scene/src/validate.rs).
# A fast-tier test (crates/involve/tests/docs.rs) fails when the committed
# file is not what this writes, so run it after changing any of them.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$here"
INVOLVE_WRITE_DOCS=1 cargo test -q -p involve --test docs the_scene_format_reference_is_what_the_code_writes
echo "docs/scene-format.md written"
