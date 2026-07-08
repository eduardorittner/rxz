//! Compatibility test harness
//!
//! This test runs the C test integration script via `cargo test`.

use std::process::Command;
use std::path::PathBuf;

#[test]
fn test_c_compatibility() {
    // Find the tests directory relative to the workspace root
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let workspace_root = PathBuf::from(manifest_dir).parent().unwrap().to_path_buf();
    let test_script = workspace_root.join("tests").join("run_c_tests.sh");
    
    println!("Running C compatibility tests from: {:?}", test_script);
    
    // Run the shell script
    let output = Command::new("bash")
        .arg(&test_script)
        .current_dir(&workspace_root)
        .output()
        .expect("Failed to execute test script");
    
    // Print output
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    
    println!("STDOUT:\n{}", stdout);
    if !stderr.is_empty() {
        println!("STDERR:\n{}", stderr);
    }
    
    // The script should exit with 0 on success
    // Note: In Phase 0, tests are expected to fail/skip, but the script itself should succeed
    assert!(output.status.success(), "Test script failed");
}
