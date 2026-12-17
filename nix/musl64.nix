# The static Linux x86-64 build's toolchain on a Nix machine
# (nixpkgs; CI uses rustup instead, .github/workflows/ci.yml):
#
#   nix-shell nix/musl64.nix --run 'cargo build --release --target x86_64-unknown-linux-musl'
#
# nixpkgs' cross rustc for x86_64-unknown-linux-musl carries the musl
# target's std (and the host's, for build scripts); the musl cross gcc
# links.  nixpkgs' musl rustc links musl dynamically by default, which
# .cargo/config.toml overrides (+crt-static): the result is a static-pie
# executable that runs in an empty root (measured).
with import <nixpkgs> {};
mkShell {
  nativeBuildInputs = [
    pkgsCross.musl64.buildPackages.rustc
    pkgsCross.musl64.buildPackages.cargo
    pkgsCross.musl64.stdenv.cc
    file
  ];
  CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER = "x86_64-unknown-linux-musl-cc";
}
