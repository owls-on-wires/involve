#!/usr/bin/env bash
# Writes docs/scene-format.md from the scene crate's own tables,
# docs/migrating.md from `involve migrate`'s (crates/scene/src/migrate.rs), and
# docs/scene.schema.json, the same tables as a JSON Schema (what `involve
# schema` prints, crates/scene/src/schema.rs):
# the fields, their types and defaults (crates/scene/src/format.rs and the
# reader's tables), the bounds and the rules (crates/scene/src/validate.rs);
# and docs/limits.md from `involve limits`' table (crates/cli/src/limits.rs),
# appending any new key to tests/limits_keys.txt (a key is never
# removed from it); docs/viewer.md and docs/protocol.md copied from
# ui/README.md's "Using the viewer" and ui/PROTOCOL.md, and docs/cli.md from
# the binary's help, `involve limits --json` and a session it runs.
# Fast-tier tests (crates/involve/tests/docs.rs, limits.rs)
# fail when a committed file is not what this writes, so run it after
# changing any of them.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$here"
INVOLVE_WRITE_DOCS=1 cargo test -q -p involve --test docs the_scene_format_reference_is_what_the_code_writes
# where each field of versions 1 to 18 went, from `involve migrate`'s own tables (since 2.0.0)
INVOLVE_WRITE_DOCS=1 cargo test -q -p involve --test docs the_migration_page_is_what_the_code_writes
# the same tables as a JSON Schema, what `involve schema` prints
INVOLVE_WRITE_DOCS=1 cargo test -q -p involve --test docs the_scene_schema_is_what_the_code_writes
INVOLVE_WRITE_DOCS=1 cargo test -q -p involve --test docs the_limits_reference_is_what_the_code_writes
INVOLVE_WRITE_DOCS=1 cargo test -q -p involve --test limits a_key_once_printed_is_never_renamed_or_dropped
# the viewer's guide and its protocol copied
# in from ui/, and the command line's page written from the binary's help,
# `involve limits --json` and a session it runs on docs/examples/3-capstan
INVOLVE_WRITE_DOCS=1 cargo test -q -p involve --test docs the_viewer_page_is_ui_readmes_using_the_viewer
INVOLVE_WRITE_DOCS=1 cargo test -q -p involve --test docs the_protocol_page_is_ui_protocol_md
INVOLVE_WRITE_DOCS=1 cargo test -q -p involve --test docs the_cli_page_is_what_the_binary_writes
echo "docs/scene-format.md, docs/migrating.md, docs/scene.schema.json, docs/limits.md, docs/viewer.md, docs/protocol.md, docs/cli.md and tests/limits_keys.txt written"
