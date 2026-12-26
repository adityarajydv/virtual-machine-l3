//! End-to-end LC-3 VM program execution tests using deterministic mock I/O.

#[test]
#[ignore = "enable once Vm, Traps, and Instructions are implemented"]
fn runs_hello_program_to_halt() {
    let _ = lc3_vm::vm::Vm::<lc3_vm::terminal::TerminalIo>::new;
}
