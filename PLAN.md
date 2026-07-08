# Rust XZ Utils - Implementation Plan

## Project Goal

Create a drop-in Rust replacement for XZ Utils with:
- **liblzma crate**: ABI-compatible with the C liblzma library
- **xz CLI**: Same arguments and behavior as the original xz tool
- **Test compatibility**: Pass all tests in the xz test suite

---

## Project Structure

```
rust-xz/
├── Cargo.toml                    # Workspace definition
├── README.md
├── ARCH.md                       # Technical architecture documentation
├── PLAN.md                       # This implementation plan
├── liblzma-core/                 # Pure Rust implementation
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       ├── format/               # .xz, .lzma format parsers
│       ├── lzma2/                # LZMA2 encoder/decoder
│       ├── lzma1/                # LZMA1 (legacy) encoder/decoder
│       ├── filters/              # Delta, BCJ filters
│       ├── range_coder/          # Range coder implementation
│       ├── check/                # CRC32, CRC64, SHA-256
│       ├── index/                # Index encoding/decoding
│       ├── stream/               # Stream encoder/decoder
│       ├── mt/                   # Multi-threading support
│       └── memlimit/             # Memory limit handling
├── liblzma-sys/                  # C FFI wrapper
│   ├── Cargo.toml
│   ├── build.rs                  # Build script for library output
│   ├── src/
│   │   └── lib.rs                # FFI exports (ALL functions from day 1)
│   └── lzma.map                  # Linker version script (Linux)
├── xz/                           # CLI binary
│   ├── Cargo.toml
│   └── src/
│       └── main.rs
└── tests/
    ├── integration/              # Rust integration tests
    ├── c_compat/                 # C compatibility tests
    └── run_c_tests.sh            # Script to run original C test suite
```

---

## Implementation Phases

### Phase 0: Test Infrastructure Setup (Week 1) ⭐ PRIORITY

**Goal:** Enable running ALL C tests from day 1, even with stub implementations

This is critical for incremental development - tests will fail initially but provide:
- A clear roadmap of what needs implementation
- Automatic regression testing as features are added
- Confidence that ABI compatibility is maintained

**Tasks:**

1. **Create Cargo workspace**
   ```toml
   # Cargo.toml
   [workspace]
   members = ["liblzma-core", "liblzma-sys", "xz"]
   resolver = "2"
   ```

2. **Define ALL FFI functions as stubs in `liblzma-sys`**
   - Every exported symbol from C liblzma must be present
   - Stub implementations return `LZMA_PROG_ERROR` or panic with "not implemented"
   - This allows linking the C test suite immediately

3. **Create build script for C test integration**
   ```bash
   # tests/run_c_tests.sh
   # 1. Build Rust liblzma-sys
   # 2. Compile C tests against Rust library
   # 3. Run tests, capture results
   # 4. Report pass/fail/skip status
   ```

4. **Document expected test status**
   - Create `tests/expected_status.txt` listing each test and expected result
   - Initially all tests should fail (stub implementation)
   - Update as implementations are completed

**Deliverable:** All C tests compile and run against Rust stubs, all fail as expected

---

### Phase 1: Foundation & Basic Types (Week 2)

**Goal:** Establish FFI-compatible types and basic infrastructure

**Tasks:**

1. **Define FFI-safe types** in `liblzma-sys/src/lib.rs`:
   ```rust
   #[repr(C)]
   pub struct lzma_stream {
       pub next_in: *const u8,
       pub avail_in: size_t,
       pub total_in: u64,
       pub next_out: *mut u8,
       pub avail_out: size_t,
       pub total_out: u64,
       pub allocator: *const lzma_allocator,
       pub internal: *mut lzma_internal,
       pub reserved: [*mut c_void; 4],
   }
   ```

2. **Define all enums and constants**:
   - `lzma_ret` return codes
   - `lzma_action` types (RUN, SYNC_FLUSH, FULL_FLUSH, FINISH)
   - `lzma_check` types (NONE, CRC32, CRC64, SHA256)
   - All preset levels and limits

3. **Implement version functions** (easy wins):
   - `lzma_version_number()` → return hardcoded version
   - `lzma_version_string()` → return version string
   - `lzma_check_is_supported()` → check support

4. **Implement memory functions**:
   - `lzma_memlimit_set()` / `lzma_memlimit_get()`
   - `lzma_memusage()` - basic estimates

**Tests that should pass after this phase:**
- `test_vli.c` - VLI constants and basic operations
- `test_check.c` - Check type detection

---

### Phase 2: Integrity Checks (Week 3)

**Goal:** Implement CRC32, CRC64, SHA-256

**Tasks:**

1. **CRC32 implementation** (`liblzma-core/src/check/crc32.rs`):
   - Table-based implementation (fast, simple)
   - Optional SIMD acceleration (later optimization)

2. **CRC64 implementation** (`liblzma-core/src/check/crc64.rs`):
   - ECMA-182 polynomial
   - Table-based or slice-by-8

3. **SHA-256 implementation** (`liblzma-core/src/check/sha256.rs`):
   - Can use `sha2` crate initially
   - Optional native implementation later

4. **FFI wrappers**:
   - `lzma_crc32()`, `lzma_crc64()`, `lzma_sha256()`

**Tests that should pass:**
- `test_check.c` - All check type tests

---

### Phase 3: Stream Flags & Headers (Week 4)

**Goal:** Implement stream header/footer encoding/decoding

**Tasks:**

1. **Stream flags structure**:
   ```rust
   #[repr(C)]
   pub struct lzma_stream_flags {
       pub version: u32,
       pub check: lzma_check,
   }
   ```

2. **Header encoding/decoding**:
   - `lzma_stream_header_encode()`
   - `lzma_stream_header_decode()`
   - Magic bytes: `FD 37 7A 58 5A 00`

3. **Footer encoding/decoding**:
   - `lzma_stream_footer_encode()`
   - `lzma_stream_footer_decode()`
   - Backward size calculation

4. **Stream flags comparison**:
   - `lzma_stream_flags_compare()`

**Tests that should pass:**
- `test_stream_flags.c` - All stream header/footer tests

---

### Phase 4: Block Header (Week 5)

**Goal:** Implement block header parsing and encoding

**Tasks:**

1. **Block header structure**:
   - Variable-length integer decoding
   - Filter flags parsing
   - Header padding and CRC32

2. **Block functions**:
   - `lzma_block_header_size()`
   - `lzma_block_header_encode()`
   - `lzma_block_header_decode()`
   - `lzma_block_uncompressed_size()`

3. **Filter flags**:
   - `lzma_filter_flags_size()`
   - `lzma_filter_flags_encode()`
   - `lzma_filter_flags_decode()`

**Tests that should pass:**
- `test_block_header.c` - All block header tests
- `test_filter_flags.c` - Filter encoding/decoding

---

### Phase 5: Index Structure (Week 6)

**Goal:** Implement index encoding/decoding

**Tasks:**

1. **Index structure**:
   - Index indicator (0x00)
   - Number of records (variable-length)
   - Record format (unpadded size + uncompressed size)

2. **Index functions**:
   - `lzma_index_init()`
   - `lzma_index_append()`
   - `lzma_index_size()`
   - `lzma_index_encode()`
   - `lzma_index_decode()`
   - `lzma_index_hash_*()` functions

**Tests that should pass:**
- `test_index.c` - Index encoding/decoding
- `test_index_hash.c` - Index hash verification

---

### Phase 6: LZMA2 Decoder (Weeks 7-10)

**Goal:** Implement LZMA2 decoder (critical path for decompression)

**Tasks:**

1. **Range decoder** (`liblzma-core/src/range_coder/`):
   - Range decoder state machine
   - Bit model, bit tree models
   - Byte tree, reverse bit tree
   - Direct bit decoding

2. **LZMA state machine**:
   - State transitions (12 states)
   - Literal, match, rep match handling
   - Distance slot decoding

3. **LZMA2 chunk decoder**:
   - Control byte parsing
   - Uncompressed chunk handling
   - LZMA chunk decompression
   - Dictionary reset, state reset

4. **Dictionary management**:
   - Circular buffer implementation
   - Range: 4 KiB to 4 GiB
   - Efficient copy operations

5. **Stream decoder**:
   - `lzma_stream_decoder()`
   - Concatenated stream support
   - Memory limit enforcement

**Tests that should pass:**
- `test_stream_buffer_decode.c` - Buffer decoding
- `test_compress.sh` - Decompression portion
- `test_microlzma.c` - MicroLZMA decoder

---

### Phase 7: Filter System (Weeks 11-12)

**Goal:** Implement all filter types

**Tasks:**

1. **Delta filter**:
   - `lzma_filter_delta()`
   - Distance parameter (1-256)
   - Byte-wise delta encoding/decoding

2. **BCJ filters** (Branch/Call/Jump):
   - x86 BCJ (most important)
   - ARM, ARM64 (ARM Thumb)
   - PowerPC, IA64, SPARC, RISC-V
   - Each with proper alignment handling

3. **Filter chain infrastructure**:
   - Chain up to 4 filters
   - Size change tracking
   - Expansion limits for security

**Tests that should pass:**
- `test_bcj_exact_size.c` - BCJ filter tests
- `test_filter_str.c` - Filter string parsing

---

### Phase 8: LZMA2 Encoder (Weeks 13-18)

**Goal:** Implement LZMA2 encoder (most complex component)

**Tasks:**

1. **Range encoder**:
   - Symmetric to decoder
   - Shift low, encode bit, encode tree

2. **Match finders**:
   - HC3, HC4 (hash chain)
   - BT2, BT3, BT4 (binary tree)
   - Optimal choice based on preset

3. **LZMA encoder core**:
   - Literal encoding
   - Match encoding
   - Rep match encoding
   - State machine

4. **LZMA2 chunk encoder**:
   - Chunk type selection
   - Uncompressed chunk detection
   - Flush and reset support

5. **Preset system**:
   - Presets 0-9
   - Dictionary size selection
   - Memory usage calculation
   - `lzma_easy_encoder()`, `lzma_easy_decoder_memusage()`

**Tests that should pass:**
- `test_compress.sh` - Full compression/decompression
- `test_compress_generated_*` - Generated data tests
- `test_memlimit.c` - Memory limit tests

---

### Phase 9: Multi-threading (Weeks 19-20)

**Goal:** Implement parallel encoding/decoding

**Tasks:**

1. **Worker thread pool**:
   - Thread creation/management
   - State machine (IDLE, RUN, FINISH, EXIT)
   - Input buffer distribution

2. **Output queue** (`lzma_outq`):
   - Thread-safe buffer queue
   - In-order output guarantee
   - Memory limit enforcement
   - `lzma_outq_enable_partial_output()`

3. **Multi-threaded encoder**:
   - `lzma_stream_encoder_mt()`
   - Block distribution
   - Progress reporting

4. **Multi-threaded decoder**:
   - `lzma_stream_decoder_mt()`
   - Block header pre-parsing
   - Worker distribution

**Tests that should pass:**
- `test_hardware.c` - CPU core detection
- All previous tests with MT options

---

### Phase 10: CLI Tool (Weeks 21-22)

**Goal:** Implement xz command-line tool

**Tasks:**

1. **Argument parsing**:
   - All flags: `-c`, `-d`, `-f`, `-k`, `-z`, `-t`, `-l`
   - Preset selection: `-0` through `-9`
   - Filter options: `--lzma2`, `--delta`, `--bcj`
   - Memory limit: `--memory`
   - Threading: `--threads`

2. **File I/O**:
   - Non-blocking I/O with `poll()`/`mio`
   - Self-pipe trick for signal handling
   - Sparse file detection/creation
   - File attribute preservation

3. **Operating modes**:
   - Compress mode
   - Decompress mode
   - Test mode (`-t`)
   - List mode (`--list`)

4. **Progress indicator**:
   - Percentage complete
   - Compression ratio
   - Speed estimation

**Tests that should pass:**
- `test_files.sh` - File handling tests
- `test_suffix.sh` - Suffix handling
- `test_scripts.sh` - Script integration

---

### Phase 11: Optimization & Polish (Weeks 23-26)

**Goal:** Performance tuning and edge case handling

**Tasks:**

1. **Performance optimization**:
   - SIMD acceleration (AVX2, SSE2, NEON)
   - Better match finding algorithms
   - Reduced allocations
   - Lock-free data structures

2. **Edge cases**:
   - Malformed input handling
   - Truncated streams
   - Memory exhaustion
   - Thread failure recovery

3. **Documentation**:
   - API documentation (rustdoc)
   - Build instructions
   - Migration guide

**Final verification:**
- All C tests pass
- Performance within 20% of reference xz
- Memory usage within 20% of reference xz

---

## Test Integration Strategy

### Running C Tests Against Rust Implementation

```bash
# Build Rust library
cd rust-xz
cargo build --release -p liblzma-sys

# Set up library path
export RUST_LZMA_LIB=$(pwd)/target/release/liblzma_sys.rlib
export RUST_LZMA_SO=$(pwd)/target/release/liblzma.so

# Compile and run C tests
cd tests/
make -f Makefile.rust check
```

### Test Status Tracking

Create `tests/STATUS.md`:

```markdown
# Test Status

| Test | Status | Notes |
|------|--------|-------|
| test_vli.c | ✅ PASS | Basic VLI operations |
| test_check.c | ✅ PASS | Check type detection |
| test_stream_flags.c | ⏳ TODO | Stream header/footer |
| test_block_header.c | ⏳ TODO | Block header parsing |
| test_filter_flags.c | ⏳ TODO | Filter encoding |
| test_index.c | ⏳ TODO | Index structure |
| test_index_hash.c | ⏳ TODO | Index hash |
| test_stream_buffer_decode.c | ⏳ TODO | Stream decoding |
| test_bcj_exact_size.c | ⏳ TODO | BCJ filters |
| test_filter_str.c | ⏳ TODO | Filter strings |
| test_hardware.c | ⏳ TODO | Hardware detection |
| test_memlimit.c | ⏳ TODO | Memory limits |
| test_microlzma.c | ⏳ TODO | MicroLZMA |
| test_compress.sh | ⏳ TODO | Full roundtrip |
| test_files.sh | ⏳ TODO | File handling |
| test_suffix.sh | ⏳ TODO | Suffix handling |
| test_scripts.sh | ⏳ TODO | Script integration |
```

### Test-Driven Development Workflow

1. **Before implementation**: Document expected test failures
2. **During implementation**: Run tests frequently, track progress
3. **After implementation**: Verify all tests pass, update STATUS.md

---

## Exported Symbols

All symbols from C liblzma must be exported. Key symbols include:

### Core Functions
- `lzma_version_number`, `lzma_version_string`
- `lzma_code`, `lzma_end`
- `lzma_easy_encoder`, `lzma_easy_decoder_memusage`
- `lzma_stream_encoder`, `lzma_stream_decoder`
- `lzma_stream_encoder_mt`, `lzma_stream_decoder_mt`
- `lzma_auto_decoder`, `lzma_alone_decoder`
- `lzma_memusage`, `lzma_memlimit_get`, `lzma_memlimit_set`
- `lzma_get_progress`

### Check Functions
- `lzma_check_is_supported`, `lzma_get_check`
- `lzma_crc32`, `lzma_crc64`, `lzma_sha256`

### Filter Functions
- `lzma_lzma_preset`, `lzma_options_lzma`
- `lzma_filter_flags_size`, `lzma_filter_flags_encode`
- All BCJ filter init functions
- Delta filter functions

### Container Functions
- `lzma_stream_header_encode`, `lzma_stream_footer_encode`
- `lzma_block_header_size`, `lzma_block_header_encode`
- `lzma_index_init`, `lzma_index_append`, `lzma_index_size`

See `ARCH.md` Appendix A for complete list.

---

## Success Criteria

1. ✅ **All exported symbols present** and callable from C
2. ✅ **All `test_*.c` unit tests pass**
3. ✅ **All `test_*.sh` integration tests pass**
4. ✅ **Compression/decompression roundtrip** matches reference xz output
5. ✅ **Performance within 20%** of reference xz (single-threaded)
6. ✅ **Performance within 10%** of reference xz (multi-threaded)
7. ✅ **Memory usage within 20%** of reference xz

---

## Timeline Summary

| Phase | Duration | Cumulative | Key Deliverable |
|-------|----------|------------|-----------------|
| 0. Test Infrastructure | 1 week | 1 week | C tests run against stubs |
| 1. Foundation | 1 week | 2 weeks | FFI types, version functions |
| 2. Integrity Checks | 1 week | 3 weeks | CRC32, CRC64, SHA-256 |
| 3. Stream Flags | 1 week | 4 weeks | Header/footer encoding |
| 4. Block Header | 1 week | 5 weeks | Block parsing |
| 5. Index | 1 week | 6 weeks | Index encoding/decoding |
| 6. LZMA2 Decoder | 4 weeks | 10 weeks | Full decompression |
| 7. Filter System | 2 weeks | 12 weeks | All filters |
| 8. LZMA2 Encoder | 6 weeks | 18 weeks | Full compression |
| 9. Multi-threading | 2 weeks | 20 weeks | MT encode/decode |
| 10. CLI Tool | 2 weeks | 22 weeks | xz binary |
| 11. Optimization | 4 weeks | 26 weeks | Performance tuning |

**Total: ~6 months for full implementation**

---

## Risk Mitigation

| Risk | Mitigation |
|------|------------|
| **ABI incompatibility** | Run C tests continuously; use `bindgen` to verify struct layouts |
| **Performance regression** | Benchmark at each phase; profile hot paths |
| **Test suite gaps** | Run full xz test suite; add fuzzing (ossfuzz) |
| **Threading bugs** | Use Rust's type system; stress testing; ThreadSanitizer |
| **Security vulnerabilities** | Fuzzing; audit of unsafe code; memory safety guarantees |

---

## References

- `ARCH.md` - Technical architecture documentation
- `src/liblzma/api/lzma.h` - Main API header
- `tests/tuktest.h` - Test framework
- [XZ Utils](https://tukaani.org/xz/)
- [LZMA SDK](https://7-zip.org/sdk.html)

---

*Document Version: 1.0*
*Created: 2026-01-08*
