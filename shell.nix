{ pkgs ? import <nixpkgs> {} }:

# The tools the gate runs, for a nix machine: rustup resolves the toolchain
# rust-toolchain.toml pins (nix/dev.nix gives the nightly rustfmt the format
# check uses); Node.js and Chromium for the web app and its e2e suite;
# valgrind for the budgets (tests/budgets.toml); Python for the fixture
# generators under tests/ and docs/examples/ and for tools/profile.sh.
pkgs.mkShell {
  buildInputs = with pkgs; [
    rustup
    nodejs
    chromium
    valgrind
    python3
    python3Packages.numpy   # tests/fixtures/npz_variants/make.py
    python3Packages.pillow  # .github/logo/favicon.py, the logo's generator
    git
    jq
    curl
    cacert
  ];

  shellHook = ''
    # Point the e2e suite at nix's Chromium and Node rather than the browsers
    # Playwright downloads (ui/README.md, "For the developer").
    export PLAYWRIGHT_NODEJS_PATH="${pkgs.nodejs}/bin/node"
    export CHROMIUM_PATH="${pkgs.chromium}/bin/chromium"
  '';
}
