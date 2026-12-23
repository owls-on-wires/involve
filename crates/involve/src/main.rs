//! The `involve` binary: the command line of `involve-cli`, nothing else,
//! so every command is testable as a library call and the binary is the
//! one file a maker downloads (a single static binary, since 0.2.0).

fn main() {
    // First, before any of Involve's own code: the x86-64 binary is built
    // for x86-64-v3 and the compiler may use AVX2 and FMA anywhere after
    // this line, so a CPU without them is refused by name (exit 69) rather
    // than killed by an illegal instruction wherever one first appears
    // (1.0.0; involve_cli::cpu says why the check is safe to run there)
    involve_cli::cpu::refuse();
    run();
}

/// Everything after the CPU check, in a function of its own so that none
/// of its code (its locals' set-up included) can be scheduled before it.
#[inline(never)]
fn run() {
    involve_cli::install_panic_hook();
    // `args_os`: `std::env::args` panics on an argument that is not UTF-8;
    // `main_os` refuses one by name instead (exit 64)
    let code = involve_cli::main_os(std::env::args_os().skip(1));
    std::process::exit(code);
}
