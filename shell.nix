{ pkgs ? import <nixpkgs> {} }:

pkgs.mkShell {
  buildInputs = with pkgs; [
    # Python interpreter (nix-managed for reproducibility)
    python311

    # UV package manager (fast pip alternative)
    uv

    # System libraries needed by Python packages
    # (CadQuery/OpenCascade dependencies)
    libGL
    libGLU
    xorg.libX11
    xorg.libXext
    xorg.libXrender
    expat

    # C++ standard library and dynamic linking dependencies
    stdenv.cc.cc.lib
    zlib
    libffi
    openssl

    # Development utilities
    git
    ripgrep
    jq

    # Terminal file manager. pkgs.yazi is the WRAPPED build: it prepends its own
    # preview helpers to yazi's PATH, so previews work without listing any of
    # them here and without a /usr/bin helper being picked up and dying on this
    # shell's LD_LIBRARY_PATH. As of yazi 26.1.22 the wrapper carries 7zz,
    # chafa, fd, ffmpeg, file, fzf, imagemagick, jq, poppler-utils, resvg,
    # ripgrep and zoxide - read it back with
    #     grep -o 'PATH[^"]*' $(readlink -f $(command -v yazi))
    # rather than trusting this list, which is a snapshot. Use yazi-unwrapped if
    # the bundle is ever unwanted.
    yazi

    # Command-line tools that MUST come from nix, not /usr/bin: the shellHook
    # below puts nix libraries on LD_LIBRARY_PATH for CadQuery's sake, and a
    # system binary linked against the system glibc then fails to start with
    # "GLIBC_2.xx not found". Anything reached from this shell belongs here.
    curl
    cacert
    poppler-utils   # pdftotext / pdftoppm - datasheets and PDF previews
    ffmpeg          # radiant-strike-mk2/src/animate.py: frames to mp4 (libx264)

    # Headless browser for scripted page access (tools/browse.py). Both from nix
    # for the same reason as above: pip's Playwright ships its own Node, linked
    # against the system glibc, and it dies on this shell's LD_LIBRARY_PATH.
    chromium
    nodejs

    # Headless 3D rendering (radiant-strike-mk2/src/render.py). VTK needs an X
    # display; there is none in this container, so render.py re-runs itself
    # under xvfb-run with Mesa's software GL (llvmpipe). Both from nix for the
    # glibc reason above; the shellHook exports their paths.
    xvfb-run
    mesa
  ];

  # Prevent UV from downloading its own Python - use nix's
  UV_PYTHON_DOWNLOADS = "never";

  shellHook = ''
    # Nix deletes its scratch TMPDIR before launching the shell, leaving
    # TMPDIR pointing at a nonexistent directory and breaking nested
    # nix-shell invocations. Point temp vars back at /tmp.
    export TMPDIR=/tmp TMP=/tmp TEMP=/tmp TEMPDIR=/tmp

    # Set library path for dynamic linking. CadQuery's OCP extension modules
    # need these, so it is exported shell-wide - which is also why /usr/bin
    # binaries can break here. Add the nix build of any tool you need above.
    export LD_LIBRARY_PATH="${pkgs.lib.makeLibraryPath [
      pkgs.stdenv.cc.cc.lib
      pkgs.zlib
      pkgs.libffi
      pkgs.openssl
      pkgs.libGL
      pkgs.libGLU
      pkgs.xorg.libX11
      pkgs.xorg.libXext
      pkgs.xorg.libXrender
      pkgs.expat
    ]}:$LD_LIBRARY_PATH"

    # Point Playwright at the nix Node and nix Chromium instead of the binaries
    # it downloads, which are linked against the system glibc.
    export PLAYWRIGHT_NODEJS_PATH="${pkgs.nodejs}/bin/node"
    export CHROMIUM_PATH="${pkgs.chromium}/bin/chromium"

    # For render.py: the virtual X server and Mesa's GL drivers. Not put on
    # LD_LIBRARY_PATH here - render.py adds Mesa only for its own process.
    export XVFB_RUN="${pkgs.xvfb-run}/bin/xvfb-run"
    export MESA_PATH="${pkgs.mesa}"

    # Load environment variables from .env
    if [ -f .env ]; then
      set -a
      source .env
      set +a
    fi

    # Auto-create and activate venv if requirements.txt exists
    if [ -f requirements.txt ]; then
      if [ ! -d ".venv" ]; then
        echo "Creating Python virtual environment..."
        uv venv
        echo "Installing dependencies from requirements.txt..."
        uv pip install -r requirements.txt
      fi
      source .venv/bin/activate
    fi

    clear
    echo ""
    echo "  ╔══════════════════════════════════════════════════════════╗"
    echo "  ║              One Zero Cloud Terminal                     ║"
    echo "  ╚══════════════════════════════════════════════════════════╝"
    echo ""
    echo "  Python $(python --version 2>&1 | cut -d' ' -f2)  •  UV $(uv --version 2>&1 | cut -d' ' -f2)"
    echo ""
    echo "  uv pip install <pkg>    Install packages"
    echo "  python script.py        Run Python"
    echo ""
  '';
}
