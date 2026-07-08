# liblzma-sys Integration Tests

This directory contains Rust integration tests for the liblzma-sys crate.

## Tests

- `compatibility_test.rs` - Runs the C test suite against the Rust implementation

## Running Tests

```bash
# Run all tests
cargo test -p liblzma-sys

# Run specific test
cargo test -p liblzma-sys test_c_compatibility
```

The test harness executes `tests/run_c_tests.sh` which:
1. Builds the Rust liblzma-sys library
2. Compiles C tests against the Rust library  
3. Runs tests and captures results
4. Reports pass/fail/skip status
