# The development toolchain on this workspace's machine (rung V.2): the
# gate's `cargo fmt --check`, `cargo clippy` and `cargo test`.
#
#   nix-shell nix/dev.nix --run 'cargo fmt --all --check && cargo clippy --all-targets -- -D warnings'
#
# Why not plain `nix-shell -p cargo rustc clippy rustfmt`: rustfmt.toml uses
# the options Google's Rust style guide names (imports_granularity,
# format_macro_matchers, hex_literal_case), which a stable-channel rustfmt
# ignores with a warning.  nixpkgs builds the same rustfmt (1.93's, the
# toolchain rust-toolchain.toml pins) with its nightly options enabled
# (`asNightly`): the same formatter, the options honoured, nothing else
# from a nightly compiler.  CI does the same with a rustup nightly rustfmt
# of the same release (.github/workflows/ci.yml).
with import <nixpkgs> {};
mkShell {
  nativeBuildInputs = [
    cargo
    rustc
    clippy
    (rustfmt.override { asNightly = true; })
  ];
}
