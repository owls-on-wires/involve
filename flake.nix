{
  # Involve as a nix package: the web app built from ui/ (npm, offline from the
  # lock file's hash), then the `involve` binary with that app compiled in, as
  # tools/release.sh builds it but with nixpkgs' toolchain. A consumer pins a
  # commit of this repository in its flake.lock and gets `involve` on its PATH;
  # the owner's package set does so for every project and the system.
  #
  #   nix build .#involve            # result/bin/involve
  #   nix run . -- version           # the commit this build names
  #
  # The toolchain is nixpkgs-unstable's rustc, at or above the 1.93 the
  # workspace requires (rust-version in Cargo.toml). Bytes differ from CI's
  # static release binaries, numbers do not (tools/release.sh says why). Tests
  # are not run here: the fast tier needs the reference set and the examples'
  # walk, which CI and the gate run.
  description = "Involve: a mechanism simulator for cables, cords and the parts they move";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      version = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).workspace.package.version;
      commit = self.shortRev or self.dirtyShortRev or "unknown";

      ui = pkgs.buildNpmPackage {
        pname = "involve-ui";
        inherit version;
        src = ./ui;
        npmDepsHash = "sha256-jN9s2HA3hQ3UfDuCsuwHc0aF5lndqh8lYh5rbTCtFsk=";
        npmBuildScript = "build";
        installPhase = ''
          runHook preInstall
          cp -r dist $out
          runHook postInstall
        '';
      };

      involve = pkgs.rustPlatform.buildRustPackage {
        pname = "involve";
        inherit version;
        src = pkgs.lib.cleanSource ./.;
        cargoLock.lockFile = ./Cargo.lock;
        cargoBuildFlags = [ "-p" "involve" ];
        doCheck = false;
        # crates/viewer/build.rs copies the app from here into the binary;
        # `involve version` names the commit.
        INVOLVE_APP_DIST = "${ui}";
        INVOLVE_GIT_COMMIT = commit;
        # The documentation this commit ships (docs/, the pages a release packs with
        # tools/pack_docs.sh), for a consumer that reads the format and output pages
        # beside the binary: involve.docs.
        passthru.docs = pkgs.runCommand "involve-docs-${version}" { } "cp -r ${./docs} $out";
        meta = {
          description = "Involve: a mechanism simulator for cables, cords and the parts they move";
          mainProgram = "involve";
        };
      };
    in {
      packages.${system} = {
        inherit involve ui;
        default = involve;
      };
    };
}
