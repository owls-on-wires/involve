# Installing Involve

Involve is one static binary. A release is one archive per platform,
named for the platform and not the version, so the address of the
newest one never changes:
`https://github.com/owls-on-wires/involve/releases/latest/download/`
followed by the archive's name below. Each archive unpacks to one
folder, `involve-<version>/`, so two releases unpacked side by side do
not collide.

## The three lines

On Linux (x86-64; on arm64 the archive is `involve-linux-arm64.tar.gz`):

```sh
curl -LO https://github.com/owls-on-wires/involve/releases/latest/download/involve-linux-x86_64.tar.gz
tar -xzf involve-linux-x86_64.tar.gz
involve-*/involve version
```

On macOS, the same with `involve-macos-arm64.tar.gz`. On Windows, in
PowerShell:

```powershell
curl.exe -LO https://github.com/owls-on-wires/involve/releases/latest/download/involve-windows-x86_64.zip
Expand-Archive involve-windows-x86_64.zip .
& (Resolve-Path .\involve-*\involve.exe) version
```

The third line runs the binary in the folder `involve-*` names. In a
folder that already holds an earlier release's `involve-<version>/`, the
pattern names both: write the new folder's name instead,
`involve-<version>/` with the release's version.

There is no install script: for one binary, the three lines are all one
would do.

## What the folder holds

```
involve-<version>/
  involve          the binary (involve.exe on Windows)
  README.md        the project's README
  CHANGELOG.md     every release's notes, newest first
  LICENSE          Apache License 2.0
  NOTICE           its notice
  docs/            this documentation, its first page docs/README.md
  examples/        each step of building-scenes.md and each case, packed
                   as a scene in one file to run and view (examples.md)
```

The binary needs nothing else in the folder to run: `docs/` and
`examples/` sit beside it for the reader, and `involve help` names
them.

## The platforms

| Platform | Archive | Built |
|---|---|---|
| Linux x86-64 | `involve-linux-x86_64.tar.gz` | on every release |
| Linux arm64 | `involve-linux-arm64.tar.gz` | on every release |
| macOS, Apple silicon | `involve-macos-arm64.tar.gz` | when asked for, added to the release after it is published |
| Windows x86-64 | `involve-windows-x86_64.zip` | when asked for, added to the release after it is published |

So a release may hold the two Linux archives alone for a while; the
link to a macOS or Windows archive then answers "not found" until it is
added. The Linux binaries link the C library statically and run on any
distribution. Each binary is checked on its own platform before it is
published (`tools/platform-check.sh` in the source): a clean run in an
empty folder and the smoke runs, judged within the tolerances. The
x86-64 Linux binary is the one held to the bit: its runs give the same
bytes as the reference outputs, every time; the other platforms' are
held to the tolerances, since their maths libraries differ in the last
bits.

## The CPU

The x86-64 binaries (Linux and Windows) are built for x86-64-v3: they
need AVX2 and FMA, which Intel's CPUs have from Haswell and AMD's from
Excavator on. On an older CPU the binary runs nothing: it says which
features the CPU lacks and prints the command that builds Involve for
it from source, and exits with the status `cli.md`'s table of exit
statuses gives "this CPU cannot run this build". The arm64 binaries
need nothing beyond their platform.

## Checking the download

The release's `SHA256SUMS` holds the SHA-256 of each archive, one line
each. Fetch it from the same address as the archive, then:

```sh
curl -LO https://github.com/owls-on-wires/involve/releases/latest/download/SHA256SUMS
sha256sum -c --ignore-missing SHA256SUMS                 # Linux
shasum -a 256 -c --ignore-missing SHA256SUMS             # macOS
```

On Windows, `Get-FileHash involve-windows-x86_64.zip` prints the hash to
compare with its line. The archives are made reproducibly (members in
name order, fixed dates, owners and modes), so the same binary and the
same sources give the same `.tar.gz` again; the `.zip`'s compressed
bytes also depend on the zlib of the machine that packed it, so
`SHA256SUMS` is the record of the one published.

## Putting `involve` on the PATH

Keep the folder whole, so `docs/` and `examples/` stay beside the
binary, and put the folder on the PATH. On Linux and macOS, for one
user (in `~/.bashrc`, `~/.zshrc` or the shell's own file):

```sh
mv involve-<version> ~/.local/share/
export PATH="$HOME/.local/share/involve-<version>:$PATH"
```

On Windows, in PowerShell, for the current user (a new window sees it):

```powershell
Move-Item .\involve-<version> $env:LOCALAPPDATA\
[Environment]::SetEnvironmentVariable("Path", "$env:LOCALAPPDATA\involve-<version>;" + [Environment]::GetEnvironmentVariable("Path", "User"), "User")
```

A newer release is a new folder: change the version in the line and
remove the old folder when done with it. On macOS, an archive saved by
a browser (not by `curl`) is quarantined, and the system refuses to run
the binary, which is not signed; `xattr -d com.apple.quarantine
involve-<version>/involve` lifts it.

## Building from source

Involve's source is at `github.com/owls-on-wires/involve`. It builds
with rustup, which reads the toolchain the source pins
(`rust-toolchain.toml`) on its own, and with Node.js for the viewer's
web app, which the binary carries inside it:

```sh
git clone https://github.com/owls-on-wires/involve
cd involve
tools/build-app.sh            # the viewer's app, into ui/dist
cargo build --release         # target/release/involve
```

A release build fails, naming `tools/build-app.sh`, without the app. For an x86-64 CPU
older than x86-64-v3, the binary's own refusal prints the build command
with the CPU level to give it. The tests are `cargo test --all` (the
fast tier; `--features reference` adds the full tier, which needs the
reference set), the format check `cargo +nightly-2025-12-04 fmt --all
--check` and the lints `cargo clippy --all-targets -- -D warnings`; the
viewer's are `npm test` and `npm run e2e` in `ui/`.
