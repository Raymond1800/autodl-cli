use std::process::Command;

#[test]
fn help_succeeds_and_lists_subcommands() {
    let bin = env!("CARGO_BIN_EXE_autodl-cli");
    let out = Command::new(bin).arg("--help").output().expect("run binary");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let stdout = String::from_utf8_lossy(&out.stdout);
    for sub in ["login", "list", "create", "info", "status", "start", "stop", "rm"] {
        assert!(stdout.contains(sub), "expected subcommand {} in --help output", sub);
    }
}

#[test]
fn missing_subcommand_exits_nonzero() {
    let bin = env!("CARGO_BIN_EXE_autodl-cli");
    let out = Command::new(bin).output().expect("run binary");
    assert!(!out.status.success(), "expected non-zero exit when no subcommand given");
}
