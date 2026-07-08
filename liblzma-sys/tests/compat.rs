//! Compatibility test harness
//!
//! Each Rust test maps to one individual C test function from the xz test suite.
//! This provides fine-grained test reporting via `cargo test`.
//!
//! In Phase 0, all C tests are expected to FAIL because we only have stub implementations.
//!

use std::path::{Path, PathBuf};
use std::process::Command;

/// Get the workspace root directory
fn get_workspace_root() -> PathBuf {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    PathBuf::from(manifest_dir).parent().unwrap().to_path_buf()
}

/// Build the library if needed (debug profile for tests)
fn build_library(workspace_root: &Path) -> Result<(), String> {
    let output = Command::new("cargo")
        .arg("build")
        .arg("-p")
        .arg("liblzma-sys")
        .current_dir(workspace_root)
        .output()
        .map_err(|e| format!("Failed to run cargo build: {}", e))?;

    if !output.status.success() {
        return Err(format!(
            "cargo build failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(())
}

/// Compile and run a single C test function
fn run_c_test_function(
    test_file: &str,
    test_func: &str,
    workspace_root: &Path,
) -> Result<bool, String> {
    let tests_dir = workspace_root.join("tests").join("xz-compat");
    let c_file = tests_dir.join(format!("{}.c", test_file));
    let test_bin = tests_dir.join(format!("{}_{}", test_file, test_func));
    // Use debug library for tests (matches cargo test profile)
    let lib_dir = workspace_root.join("target").join("debug");

    // Check if test file exists
    if !c_file.exists() {
        return Err("test file not found".to_string());
    }

    // Compile test with specific test function filter
    // The xz-compat directory contains all required headers (copied from xz source)
    // Note: Library must come AFTER source file for GCC linker
    let lib_static = lib_dir.join("libliblzma_sys.a");
    let compile_output = Command::new("gcc")
        .arg("-I")
        .arg(workspace_root.join("liblzma-sys").join("src"))
        .arg("-I")
        .arg(&tests_dir)
        .arg("-o")
        .arg(&test_bin)
        .arg(&c_file)
        .arg(&lib_static)
        .env("LD_LIBRARY_PATH", &lib_dir)
        .output()
        .map_err(|e| format!("Failed to run gcc: {}", e))?;

    if !compile_output.status.success() {
        return Err("compilation failed".to_string());
    }

    // Run test with specific function filter (tuktest supports filtering via env or args)
    // Set current directory to tests_dir so test can find files/ subdirectory
    let run_output = Command::new(&test_bin)
        .current_dir(&tests_dir)
        .env("LD_LIBRARY_PATH", &lib_dir)
        .env("TUKTEST_RUN", test_func) // tuktest filter
        .output()
        .map_err(|e| format!("Failed to run test: {}", e))?;

    // Clean up
    let _ = std::fs::remove_file(&test_bin);

    // Capture output for error reporting
    let stdout = String::from_utf8_lossy(&run_output.stdout);
    let stderr = String::from_utf8_lossy(&run_output.stderr);

    if !run_output.status.success() {
        // Return output along with failure status
        return Err(format!(
            "Test failed with output:\nstdout:\n{}\nstderr:\n{}",
            stdout, stderr
        ));
    }

    // Return true if test passed
    Ok(run_output.status.success())
}

/// Generate a rust test function for each C test function
macro_rules! generate_c_test_func {
    ($test_name:ident, $file:expr, $func:expr) => {
        #[test]
        fn $test_name() {
            let workspace_root = get_workspace_root();

            // Build library first
            build_library(&workspace_root).expect("Failed to build library");

            // Run the C test function
            let result = run_c_test_function($file, $func, &workspace_root);

            match result {
                Ok(true) => {}
                Ok(false) => {
                    panic!("Test {}.{} FAILED", $file, $func);
                }
                Err(msg) => {
                    panic!("Test {}.{} FAILED: {}", $file, $func, msg);
                }
            }
        }
    };
}

// ============================================================================
// test_bcj_exact_size.c tests (2 tests)
// ============================================================================
generate_c_test_func!(test_empty_block, "test_bcj_exact_size", "test_empty_block");
generate_c_test_func!(test_exact_size, "test_bcj_exact_size", "test_exact_size");

// ============================================================================
// test_block_header.c tests (3 tests)
// ============================================================================
generate_c_test_func!(
    test_lzma_block_header_decode,
    "test_block_header",
    "test_lzma_block_header_decode"
);
generate_c_test_func!(
    test_lzma_block_header_encode,
    "test_block_header",
    "test_lzma_block_header_encode"
);
generate_c_test_func!(
    test_lzma_block_header_size,
    "test_block_header",
    "test_lzma_block_header_size"
);

// ============================================================================
// test_check.c tests (7 tests)
// ============================================================================
generate_c_test_func!(test_lzma_check_size, "test_check", "test_lzma_check_size");
generate_c_test_func!(test_lzma_crc32, "test_check", "test_lzma_crc32");
generate_c_test_func!(test_lzma_crc64, "test_check", "test_lzma_crc64");
generate_c_test_func!(
    test_lzma_get_check_mt,
    "test_check",
    "test_lzma_get_check_mt"
);
generate_c_test_func!(
    test_lzma_get_check_st,
    "test_check",
    "test_lzma_get_check_st"
);
generate_c_test_func!(
    test_lzma_supported_checks,
    "test_check",
    "test_lzma_supported_checks"
);

// ============================================================================
// test_filter_flags.c tests (3 tests)
// ============================================================================
generate_c_test_func!(
    test_lzma_filter_flags_decode,
    "test_filter_flags",
    "test_lzma_filter_flags_decode"
);
generate_c_test_func!(
    test_lzma_filter_flags_encode,
    "test_filter_flags",
    "test_lzma_filter_flags_encode"
);
generate_c_test_func!(
    test_lzma_filter_flags_size,
    "test_filter_flags",
    "test_lzma_filter_flags_size"
);

// ============================================================================
// test_filter_str.c tests (3 tests)
// ============================================================================
generate_c_test_func!(
    test_lzma_str_from_filters,
    "test_filter_str",
    "test_lzma_str_from_filters"
);
generate_c_test_func!(
    test_lzma_str_list_filters,
    "test_filter_str",
    "test_lzma_str_list_filters"
);
generate_c_test_func!(
    test_lzma_str_to_filters,
    "test_filter_str",
    "test_lzma_str_to_filters"
);

// ============================================================================
// test_hardware.c tests (2 tests)
// ============================================================================
generate_c_test_func!(
    test_lzma_cputhreads,
    "test_hardware",
    "test_lzma_cputhreads"
);
generate_c_test_func!(test_lzma_physmem, "test_hardware", "test_lzma_physmem");

// ============================================================================
// test_index.c tests (27 tests)
// ============================================================================
generate_c_test_func!(
    test_decode_empty_and_append,
    "test_index",
    "test_decode_empty_and_append"
);
generate_c_test_func!(
    test_lzma_index_append,
    "test_index",
    "test_lzma_index_append"
);
generate_c_test_func!(
    test_lzma_index_block_count,
    "test_index",
    "test_lzma_index_block_count"
);
generate_c_test_func!(
    test_lzma_index_buffer_decode,
    "test_index",
    "test_lzma_index_buffer_decode"
);
generate_c_test_func!(
    test_lzma_index_buffer_encode,
    "test_index",
    "test_lzma_index_buffer_encode"
);
generate_c_test_func!(test_lzma_index_cat, "test_index", "test_lzma_index_cat");
generate_c_test_func!(
    test_lzma_index_checks,
    "test_index",
    "test_lzma_index_checks"
);
generate_c_test_func!(
    test_lzma_index_decoder,
    "test_index",
    "test_lzma_index_decoder"
);
generate_c_test_func!(test_lzma_index_dup, "test_index", "test_lzma_index_dup");
generate_c_test_func!(
    test_lzma_index_encoder,
    "test_index",
    "test_lzma_index_encoder"
);
generate_c_test_func!(
    test_lzma_index_file_size,
    "test_index",
    "test_lzma_index_file_size"
);
generate_c_test_func!(
    test_lzma_index_iter_init,
    "test_index",
    "test_lzma_index_iter_init"
);
generate_c_test_func!(
    test_lzma_index_iter_locate,
    "test_index",
    "test_lzma_index_iter_locate"
);
generate_c_test_func!(
    test_lzma_index_iter_next,
    "test_index",
    "test_lzma_index_iter_next"
);
generate_c_test_func!(
    test_lzma_index_iter_rewind,
    "test_index",
    "test_lzma_index_iter_rewind"
);
generate_c_test_func!(
    test_lzma_index_memusage,
    "test_index",
    "test_lzma_index_memusage"
);
generate_c_test_func!(
    test_lzma_index_memused,
    "test_index",
    "test_lzma_index_memused"
);
generate_c_test_func!(test_lzma_index_size, "test_index", "test_lzma_index_size");
generate_c_test_func!(
    test_lzma_index_stream_count,
    "test_index",
    "test_lzma_index_stream_count"
);
generate_c_test_func!(
    test_lzma_index_stream_flags,
    "test_index",
    "test_lzma_index_stream_flags"
);
generate_c_test_func!(
    test_lzma_index_stream_padding,
    "test_index",
    "test_lzma_index_stream_padding"
);
generate_c_test_func!(
    test_lzma_index_stream_size,
    "test_index",
    "test_lzma_index_stream_size"
);
generate_c_test_func!(
    test_lzma_index_total_size,
    "test_index",
    "test_lzma_index_total_size"
);
generate_c_test_func!(
    test_lzma_index_uncompressed_size,
    "test_index",
    "test_lzma_index_uncompressed_size"
);

// ============================================================================
// test_index_hash.c tests (4 tests)
// ============================================================================
generate_c_test_func!(
    test_lzma_index_hash_append,
    "test_index_hash",
    "test_lzma_index_hash_append"
);
generate_c_test_func!(
    test_lzma_index_hash_decode,
    "test_index_hash",
    "test_lzma_index_hash_decode"
);
generate_c_test_func!(
    test_lzma_index_hash_init,
    "test_index_hash",
    "test_lzma_index_hash_init"
);
generate_c_test_func!(
    test_lzma_index_hash_size,
    "test_index_hash",
    "test_lzma_index_hash_size"
);

// ============================================================================
// test_lzip_decoder.c tests (13 tests)
// ============================================================================
generate_c_test_func!(test_concatenated, "test_lzip_decoder", "test_concatenated");
generate_c_test_func!(test_crc, "test_lzip_decoder", "test_crc");
generate_c_test_func!(
    test_invalid_dictionary_size,
    "test_lzip_decoder",
    "test_invalid_dictionary_size"
);
generate_c_test_func!(
    test_invalid_magic_bytes,
    "test_lzip_decoder",
    "test_invalid_magic_bytes"
);
generate_c_test_func!(
    test_invalid_member_size,
    "test_lzip_decoder",
    "test_invalid_member_size"
);
generate_c_test_func!(
    test_invalid_memlimit,
    "test_lzip_decoder",
    "test_invalid_memlimit"
);
generate_c_test_func!(
    test_invalid_uncomp_size,
    "test_lzip_decoder",
    "test_invalid_uncomp_size"
);
generate_c_test_func!(
    test_invalid_version,
    "test_lzip_decoder",
    "test_invalid_version"
);
generate_c_test_func!(test_options, "test_lzip_decoder", "test_options");
generate_c_test_func!(test_v0_decode, "test_lzip_decoder", "test_v0_decode");
generate_c_test_func!(test_v0_trailing, "test_lzip_decoder", "test_v0_trailing");
generate_c_test_func!(test_v1_decode, "test_lzip_decoder", "test_v1_decode");
generate_c_test_func!(test_v1_trailing, "test_lzip_decoder", "test_v1_trailing");

// ============================================================================
// test_memlimit.c tests (4 tests)
// ============================================================================
generate_c_test_func!(
    test_memlimit_alone_decoder,
    "test_memlimit",
    "test_memlimit_alone_decoder"
);
generate_c_test_func!(
    test_memlimit_auto_decoder,
    "test_memlimit",
    "test_memlimit_auto_decoder"
);
generate_c_test_func!(
    test_memlimit_stream_decoder,
    "test_memlimit",
    "test_memlimit_stream_decoder"
);
generate_c_test_func!(
    test_memlimit_stream_decoder_mt,
    "test_memlimit",
    "test_memlimit_stream_decoder_mt"
);

// ============================================================================
// test_microlzma.c tests (10 tests)
// ============================================================================
generate_c_test_func!(
    test_decode_bad_lzma_properties,
    "test_microlzma",
    "test_decode_bad_lzma_properties"
);
generate_c_test_func!(
    test_decode_comp_size_wrong,
    "test_microlzma",
    "test_decode_comp_size_wrong"
);
generate_c_test_func!(test_decode_options, "test_microlzma", "test_decode_options");
generate_c_test_func!(
    test_decode_uncomp_size_is_exact,
    "test_microlzma",
    "test_decode_uncomp_size_is_exact"
);
generate_c_test_func!(
    test_decode_uncomp_size_wrong,
    "test_microlzma",
    "test_decode_uncomp_size_wrong"
);
generate_c_test_func!(test_encode_actions, "test_microlzma", "test_encode_actions");
generate_c_test_func!(test_encode_basic, "test_microlzma", "test_encode_basic");
generate_c_test_func!(test_encode_options, "test_microlzma", "test_encode_options");
generate_c_test_func!(
    test_encode_small_out,
    "test_microlzma",
    "test_encode_small_out"
);

// ============================================================================
// test_stream_buffer_decode.c tests (3 tests)
// ============================================================================
generate_c_test_func!(
    test_buf_error,
    "test_stream_buffer_decode",
    "test_buf_error"
);
generate_c_test_func!(
    test_data_error,
    "test_stream_buffer_decode",
    "test_data_error"
);
generate_c_test_func!(test_success, "test_stream_buffer_decode", "test_success");

// ============================================================================
// test_stream_flags.c tests (6 tests)
// ============================================================================
generate_c_test_func!(
    test_lzma_stream_flags_compare,
    "test_stream_flags",
    "test_lzma_stream_flags_compare"
);
generate_c_test_func!(
    test_lzma_stream_footer_decode,
    "test_stream_flags",
    "test_lzma_stream_footer_decode"
);
generate_c_test_func!(
    test_lzma_stream_footer_encode,
    "test_stream_flags",
    "test_lzma_stream_footer_encode"
);
generate_c_test_func!(
    test_lzma_stream_header_decode,
    "test_stream_flags",
    "test_lzma_stream_header_decode"
);
generate_c_test_func!(
    test_lzma_stream_header_encode,
    "test_stream_flags",
    "test_lzma_stream_header_encode"
);

// ============================================================================
// test_vli.c tests (3 tests)
// ============================================================================
generate_c_test_func!(test_lzma_vli_decode, "test_vli", "test_lzma_vli_decode");
generate_c_test_func!(test_lzma_vli_encode, "test_vli", "test_lzma_vli_encode");
generate_c_test_func!(test_lzma_vli_size, "test_vli", "test_lzma_vli_size");
