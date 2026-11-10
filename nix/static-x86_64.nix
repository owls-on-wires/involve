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
  nativeBuildInputs = [ rustc cargo file ];
  # libc.a, libm.a, libpthread.a for the static-pie link, given to the
  # target's link only (-L native=$GLIBC_STATIC): in buildInputs the cc
  # wrapper would hand them to the build scripts' dynamic links too
  GLIBC_STATIC = "${glibc.static}/lib";
}
