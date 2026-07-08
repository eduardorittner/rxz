# Test Status

Tracking test pass/fail status as implementation progresses.

## Phase 0: Test Infrastructure Setup

| Test | Status | Notes |
|------|--------|-------|
| test_vli.c | ⏳ TODO | Basic VLI operations |
| test_check.c | ⏳ TODO | Check type detection |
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

## Legend

- ✅ PASS - Test passes
- ❌ FAIL - Test fails (expected for Phase 0)
- ⏳ TODO - Not yet implemented
- 🚧 WIP - Work in progress

## Notes

- **Phase 0**: All tests expected to fail due to stub implementations
- **Phase 1**: `test_check` should pass after version functions implemented
- **Phase 2**: `test_check` fully passes after CRC implementation
