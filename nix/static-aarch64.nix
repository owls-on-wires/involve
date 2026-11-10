# The static Linux arm64 release build's toolchain, cross-compiled on this
# workspace's x86-64 machine (rung R.8; nixpkgs' cross rustc for
# aarch64-unknown-linux-gnu, its cross gcc and its static glibc, all from
# the binary cache):
#
#   nix-shell nix/static-aarch64.nix --run 'tools/release.sh'      (or by hand:)
#   nix-shell nix/static-aarch64.nix --run 'cargo build --release --locked -p involve --no-default-features \
#       --target aarch64-unknown-linux-gnu --config "target.aarch64-unknown-linux-gnu.rustflags=[\"-C\",\"target-feature=+crt-static\",\"-L\",\"native=$GLIBC_STATIC\"]"'

#
# Static glibc, as nix/static-x86_64.nix says why.  qemu's user-mode
# emulator runs the result here (`qemu-aarch64 involve version`), which is
# how tools/release.sh checks it without an arm64 machine.  Its numbers are
# arm64 glibc's libm and arm64's own FMA: the reference set's tolerances
# judge it, never bit equality (RUST-GOAL.md, the note after rung R.6).
with import <nixpkgs> {};
let cross = pkgsCross.aarch64-multiplatform; in
mkShell {
  nativeBuildInputs = [
    cross.buildPackages.rustc
    cross.buildPackages.cargo
    cross.stdenv.cc
    qemu-user
    file
  ];
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER = "aarch64-unknown-linux-gnu-cc";
  # the cross glibc's static archives, for the target's link only (as in
  # nix/static-x86_64.nix)
  GLIBC_STATIC = "${cross.glibc.static}/lib";
}
