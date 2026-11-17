# The static Linux x86-64 release build's toolchain on this workspace's
# machine (rung R.8; nixpkgs, from its binary cache):
#
#   nix-shell nix/static-x86_64.nix --run 'tools/release.sh'      (or by hand:)
#   nix-shell nix/static-x86_64.nix --run 'cargo build --release --locked -p involve --no-default-features \
#       --target x86_64-unknown-linux-gnu --config "target.x86_64-unknown-linux-gnu.rustflags=[\"-C\",\"target-feature=+crt-static\",\"-L\",\"native=$GLIBC_STATIC\"]"'

#
# glibc linked statically (static-pie), not musl: the tendon mode's numbers
# go through libm (sin, cos, atan2, exp, ...), and the reference set's are
# glibc's.  A musl build computes them with musl's libm and differed from
# the reference in the last bits of every level 5 run (rung R.8, measured);
# a static glibc build is the dynamic build's arithmetic to the bit (the
# same libm, its ifunc variants chosen the same way at start-up).  Without
# the GPU probe (--no-default-features): a static executable cannot load a
# Vulkan loader (crates/cli/src/gpu.rs).
with import <nixpkgs> {};
mkShell {
  # rustup, not nixpkgs' rustc and cargo: this machine's channel (25.05)
  # fell behind the pinned 1.93 (rust-toolchain.toml; CONTRIBUTING.md), and
  # rustup's build of that release links against nixpkgs' static glibc as
  # the nixpkgs compiler did (M.6's record, 2026-11-13: two builds from one
  # ref give the same bytes).  The compiler is then rustup's, not the
  # channel's: other bytes than v1.1's release, never other numbers.
  nativeBuildInputs = [ rustup file ];
  # libc.a, libm.a, libpthread.a for the static-pie link, given to the
  # target's link only (-L native=$GLIBC_STATIC): in buildInputs the cc
  # wrapper would hand them to the build scripts' dynamic links too
  GLIBC_STATIC = "${glibc.static}/lib";
}
