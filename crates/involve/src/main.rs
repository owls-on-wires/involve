//! The `involve` binary: the command line of `involve-cli`, nothing else,
//! so every command is testable as a library call and the binary is the
//! one file a maker downloads (RUST-GOAL.md, ground rule 6).

fn main() {
    involve_cli::install_panic_hook();
    let args: Vec<String> = std::env::args().skip(1).collect();
    // stdout and stderr unlocked: a lock held here for the whole command
    // would leave a pool thread's panic hook waiting on stderr for ever
    let code = involve_cli::main_with(&args, &mut std::io::stdout(), &mut std::io::stderr());
    std::process::exit(code);
}
