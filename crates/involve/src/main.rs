//! The `involve` binary: the command line of `involve-cli`, nothing else,
//! so every command is testable as a library call and the binary is the
//! one file a maker downloads (RUST-GOAL.md, ground rule 6).

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = involve_cli::main_with(
        &args,
        &mut std::io::stdout().lock(),
        &mut std::io::stderr().lock(),
    );
    std::process::exit(code);
}
