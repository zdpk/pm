//! OS-level coverage uses isolated PM state and OS-selected test-only ports.
#[test]
fn lifecycle_integration() {
    let output = std::process::Command::new("python3")
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/lifecycle.py"))
        .arg(env!("CARGO_BIN_EXE_pm"))
        .output()
        .expect("run lifecycle integration harness");
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    println!("{}", String::from_utf8_lossy(&output.stdout));
}
