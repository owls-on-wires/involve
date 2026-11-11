//! The `involve` binary: the command line of `involve-cli`, nothing else,
//! so every command is testable as a library call and the binary is the
//! one file a maker downloads (RUST-GOAL.md, ground rule 6).

fn main() {
    involve_cli::install_panic_hook();
    // `args_os`: `std::env::args` panics on an argument that is not UTF-8;
    // `main_os` refuses one by name instead (exit 64)
    let code = involve_cli::main_os(std::env::args_os().skip(1));
    std::process::exit(code);
}
