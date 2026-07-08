//! Build script for liblzma-sys
//!
//! Phase 0: Minimal build script - version script will be added in later phases

fn main() {
    // Re-run if build script changes
    println!("cargo:rerun-if-changed=build.rs");
}
