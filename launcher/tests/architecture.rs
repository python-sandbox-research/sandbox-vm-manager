use std::fs;
use std::path::Path;
use std::process::Command;

#[test]
fn domain_and_application_compile_with_only_std() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let temp = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let core = temp.join("launcher_core.rs");
    fs::write(
        &core,
        format!(
            "#[path = {:?}] pub mod error;
        pub mod launches {{
            #[path = {:?}] pub mod domain;
            #[path = {:?}] pub mod application;
        }}",
            src.join("error.rs"),
            src.join("launches/domain/mod.rs"),
            src.join("launches/application/mod.rs"),
        ),
    )
    .unwrap();
    let output = Command::new("rustc")
        .args([
            "--edition=2024",
            "--crate-type=lib",
            "--emit=metadata",
            "--out-dir",
        ])
        .arg(temp)
        .arg(core)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
