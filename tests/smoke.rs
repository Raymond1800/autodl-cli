use std::process::Command;

#[test]
fn binary_runs() {
    let bin = env!("CARGO_BIN_EXE_autodl_cli");
    let out = Command::new(bin).output().expect("run binary");
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "autodl_cli scaffold"
    );
}
