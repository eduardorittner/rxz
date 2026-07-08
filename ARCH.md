# XZ Utils Technical Architecture Report

## Executive Summary

This document provides a comprehensive technical analysis of the XZ Utils codebase, covering its architecture, compression algorithms, threading model, I/O handling, and file formats. This report is intended to serve as a reference for developing an ABI-compatible Rust alternative to liblzma.

---

## Table of Contents

1. [Project Structure Overview](#1-project-structure-overview)
2. [File Formats](#2-file-formats)
3. [liblzma Library Architecture](#3-liblzma-library-architecture)
4. [Compression Algorithms](#4-compression-algorithms)
5. [Filter System](#5-filter-system)
6. [Threading Model](#6-threading-model)
7. [I/O Handling](#7-io-handling)
8. [Command-Line Tools](#8-command-line-tools)
9. [Memory Management](#9-memory-management)
10. [Error Handling](#10-error-handling)
11. [ABI Compatibility Considerations](#11-abi-compatibility-considerations)

---

## 1. Project Structure Overview

### 1.1 Directory Layout

```
xz/
├── src/
│   ├── common/           # Shared utilities (tuklib)
│   ├── liblzma/          # Core compression library
│   │   ├── api/          # Public API headers
│   │   ├── check/        # Integrity checks (CRC32, CRC64, SHA-256)
│   │   ├── common/       # Common encoder/decoder infrastructure
│   │   ├── delta/        # Delta filter
│   │   ├── lz/           # LZ (Lempel-Ziv) layer
│   │   ├── lzma/         # LZMA/LZMA2 algorithms
│   │   ├── rangecoder/   # Range coder implementation
│   │   └── simple/       # BCJ (Branch/Call/Jump) filters
│   ├── xz/               # Main xz command-line tool
│   ├── xzdec/            # Minimal decoder tools
│   └── lzmainfo/         # LZMA file information tool
├── tests/                # Test suite
├── doc/                  # Documentation
└── scripts/              # Helper scripts (xzgrep, xzdiff, etc.)
```

### 1.2 Core Components

| Component | Purpose |
|-----------|---------|
| **liblzma** | Core compression/decompression library with zlib-like API |
| **xz** | Full-featured command-line tool |
| **xzdec/lzmadec** | Minimal decoder-only tools |
| **tuklib** | Portability layer for system-specific functionality |

---

## 2. File Formats

### 2.1 .xz File Format

The .xz format is the native container format, consisting of:

#### Stream Structure
```
+----------------+----------------+-----+----------------+
| Stream Header  | Block 0        | ... | Block N        |
+----------------+----------------+-----+----------------+
| Index          | Stream Footer  | Padding (optional)   |
+----------------+----------------+---------------------+
```

#### Stream Header (12 bytes)
| Offset | Size | Field |
|--------|------|-------|
| 0-5 | 6 | Magic bytes: `FD 37 7A 58 5A 00` |
| 6-7 | 2 | Stream Flags (version + check type) |
| 8-11 | 4 | CRC32 of Stream Flags |

#### Stream Footer (12 bytes)
| Offset | Size | Field |
|--------|------|-------|
| 0-3 | 4 | CRC32 |
| 4-7 | 4 | Backward Size (Index size / 4 - 1) |
| 8-9 | 2 | Stream Flags (copy of header) |
| 10-11 | 2 | Magic bytes: `59 5A` ("YZ") |

#### Block Structure
```
+---------------+----------------+---------------+--------+
| Block Header  | Compressed Data| Block Padding | Check  |
+---------------+----------------+---------------+--------+
```

**Block Header** (variable, 8-1024 bytes):
- Block Header Size (1 byte): Size in 4-byte units, minus 1
- Block Flags (1 byte): Number of filters, optional size fields
- Compressed Size (variable): Optional, variable-length integer
- Uncompressed Size (variable): Optional, variable-length integer  
- Filter Flags (variable): List of filter ID + properties
- Header Padding: Null bytes to align to 4-byte boundary
- CRC32: CRC of entire header except CRC field

**Variable-Length Integer Encoding:**
- Values 0-127: Single byte
- Larger values: Multiple bytes, high bit set on all but last byte
- Maximum: 63-bit value (9 bytes max)

#### Index Structure
```
+-----------------+-------------------+----------------+-----------+-----+
| Index Indicator | Number of Records | Record 0...N   | Padding   | CRC |
| (0x00)          | (variable)        | (variable)     | (0-3 bytes)|     |
+-----------------+-------------------+----------------+-----------+-----+
```

**Record Structure:**
- Unpadded Size (variable): Block Header + Compressed Data + Check
- Uncompressed Size (variable): Size of data after decompression

### 2.2 .lzma File Format (Legacy)

Simpler legacy format (LZMA_Alone):

```
+------------+----+----+----+----+--+--+--+--+--+--+--+--+
| Properties |  Dictionary Size  |   Uncompressed Size   |
+------------+----+----+----+----+--+--+--+--+--+--+--+--+
|                    LZMA Compressed Data                |
+--+--+--+--+--+--+--+--+--+--+--+--+--+--+--+--+--+--+--+
```

**Header (13 bytes):**
- Properties (1 byte): Encoded as `(pb * 5 + lp) * 9 + lc`
- Dictionary Size (4 bytes): Little-endian uint32
- Uncompressed Size (8 bytes): Little-endian uint64, or `0xFFFFFFFFFFFFFFFF` for unknown

---

## 3. liblzma Library Architecture

### 3.1 Public API Design

The API follows a zlib-like streaming model:

```c
typedef struct {
    const uint8_t *next_in;
    size_t avail_in;
    uint64_t total_in;
    
    uint8_t *next_out;
    size_t avail_out;
    uint64_t total_out;
    
    const lzma_allocator *allocator;
    lzma_internal *internal;
    // Reserved fields for ABI stability
} lzma_stream;
```

**Key Functions:**
- `lzma_code(strm, action)` - Main encoding/decoding function
- `lzma_end(strm)` - Free resources
- `lzma_memlimit_set/get()` - Memory limit control
- `lzma_get_progress()` - Thread-safe progress info

### 3.2 Action Types

| Action | Encoder Behavior | Decoder Behavior |
|--------|-----------------|------------------|
| `LZMA_RUN` | Encode as much as possible | Decode as much as possible |
| `LZMA_SYNC_FLUSH` | Flush buffered data (latency) | Not supported |
| `LZMA_FULL_FLUSH` | Complete current Block | Not supported |
| `LZMA_FULL_BARRIER` | Complete Block (async) | Not supported |
| `LZMA_FINISH` | Finish stream | Finish concatenated streams |

### 3.3 Return Codes

```c
typedef enum {
    LZMA_OK = 0,           // Success, continue
    LZMA_STREAM_END = 1,   // Completed successfully
    LZMA_NO_CHECK = 2,     // No integrity check (warning)
    LZMA_UNSUPPORTED_CHECK = 3,  // Check type not supported
    LZMA_GET_CHECK = 4,    // Check type now available
    LZMA_MEM_ERROR = 5,    // Memory allocation failed
    LZMA_MEMLIMIT_ERROR = 6,  // Memory limit reached
    LZMA_FORMAT_ERROR = 7, // Unknown file format
    LZMA_OPTIONS_ERROR = 8,  // Invalid/unsupported options
    LZMA_DATA_ERROR = 9,   // Data corrupt
    LZMA_BUF_ERROR = 10,   // No progress possible
    LZMA_PROG_ERROR = 11,  // Programming error
    LZMA_SEEK_NEEDED = 12, // Seek required (random access)
} lzma_ret;
```

### 3.4 Internal Coder Chain

liblzma uses a chain-of-responsibility pattern:

```
lzma_stream
    └── lzma_internal
        └── lzma_next_coder (chain head)
            ├── code() function pointer
            ├── update() function pointer  
            ├── end() function pointer
            ├── coder (opaque state)
            └── next (pointer to next coder in chain)
```

Each filter in the chain is a `lzma_next_coder`, allowing flexible filter composition.

---

## 4. Compression Algorithms

### 4.1 LZMA2 (Primary Algorithm)

LZMA2 is an extension of LZMA with:
- Support for flushing/resetting
- Uncompressed chunks for incompressible data
- Better multithreading support
- Easier stateful decoder implementation

#### LZMA2 Chunk Format

**Control Byte:**
| Bits | Value | Meaning |
|------|-------|---------|
| 7-6 | 11 | LZMA chunk |
| 7-6 | 01/10 | Uncompressed chunk |
| 7-6 | 00 | End of payload marker |
| 5 | 1 | Dictionary reset |
| 4 | 1 | State reset (LZMA) / Properties follow |

**LZMA Chunk Header:**
```
+--------+--------+--------+--------+--------+--------+
| Control | Uncompressed Size (3) | Compressed Size (2) | Props? |
+--------+--------+--------+--------+--------+--------+
```

**Uncompressed Chunk Header:**
```
+--------+--------+--------+
| Control | Uncompressed Size (2) |
+--------+--------+--------+
```

#### LZMA Algorithm Internals

LZMA uses:
- **LZ77** with large dictionary (4 KiB - 4 GiB)
- **Range coding** for entropy encoding
- **Complex context modeling** with adaptive probabilities

**LZMA Symbol Types:**
1. **Literal** - Single byte (8-bit symbol via binary tree)
2. **Match** - Length + distance pair
3. **Repeated Match** - Uses one of 4 recent distances

**State Machine:**
```c
typedef enum {
    STATE_LIT_LIT,    // 0
    STATE_MATCH_LIT,  // 1
    STATE_REP_LIT,    // 2
    STATE_SHORTREP_LIT,  // 3
    STATE_LIT_MATCH,  // 4
    STATE_LIT_LONGREP,  // 5
    STATE_LIT_SHORTREP,  // 6
    STATE_NONLIT_MATCH,  // 7
    STATE_NONLIT_REP,   // 8
} lzma_lzma_state;
```

**Match Distance Encoding:**
- Distances 0-3: Recent distances (rep0-rep3)
- Distance encoding uses:
  - 6-bit slot (highest 2 bits of distance)
  - Direct bits for middle range
  - 4-bit alignment for distances ≥ 128

**Length Encoding:**
- Choice bit selects low (3 bits) or mid/high
- Second choice selects mid (3 bits) or high (8 bits)
- Total: 2-11 bits depending on length

### 4.2 LZMA1 (Legacy)

Original LZMA algorithm, only used in .lzma format. Key differences from LZMA2:
- No chunk structure
- No uncompressed chunks
- End-of-stream marker required
- Single continuous stream

### 4.3 Range Coder

The range coder is an arithmetic coder variant:

**Encoder State:**
```c
typedef struct {
    uint64_t low;      // Low end of range
    uint32_t range;    // Size of range
    uint32_t cache;    // Pending output byte
    uint64_t cache_size;
    uint8_t *buf;
    size_t buf_size;
    size_t buf_pos;
} lzma_range_encoder;
```

**Probability Type:**
```c
typedef uint16_t probability;
#define NUM_BIT_MODEL_TOTAL_BITS 11
#define PROB_INIT_VAL (1 << (NUM_BIT_MODEL_TOTAL_BITS - 1))  // 1024
```

Probabilities are 11-bit values representing P(0) ≈ prob / 2048.

---

## 5. Filter System

### 5.1 Filter Architecture

Filters are chained together, with output of one becoming input of the next:

```
Input → Filter N → ... → Filter 1 → Filter 0 → Output
       (first)                          (last = compressor)
```

**Filter Chain Rules:**
- Maximum 4 filters
- Maximum 2 non-last filters that change data size
- Non-last filters should have expansion limits (security)

### 5.2 Built-in Filters

#### LZMA2 (Filter ID: 0x21)
- Must be last filter
- Changes size
- Properties: 1 byte (dictionary size)

#### Delta (Filter ID: 0x03)
- Non-last filter only
- Does not change size
- Properties: 1 byte (distance 1-256)
- Encodes difference from byte N positions back

#### BCJ Filters (Branch/Call/Jump)
Convert relative addresses to absolute for better compression:

| Filter ID | Architecture | Alignment | Properties |
|-----------|-------------|-----------|------------|
| 0x04 | x86 | 1 byte | 0 or 4 bytes (start offset) |
| 0x05 | PowerPC | 4 bytes | 0 or 4 bytes |
| 0x06 | IA64 | 16 bytes | 0 or 4 bytes |
| 0x07 | ARM | 4 bytes | 0 or 4 bytes |
| 0x08 | ARM Thumb | 2 bytes | 0 or 4 bytes |
| 0x09 | SPARC | 4 bytes | 0 or 4 bytes |
| 0x0A | ARM64 | 4 bytes (4096 optimal) | 0 or 4 bytes |
| 0x0B | RISC-V | 2 bytes | 0 or 4 bytes |

**BCJ Operation:**
```c
// Example: x86 CALL instruction conversion
// Relative: E8 xx xx xx xx  (CALL rel32)
// Absolute: Convert to absolute address using current position
```

### 5.3 Filter Properties Encoding

Each filter has:
- Filter ID (variable-length integer)
- Size of Properties (variable-length integer)
- Filter Properties (raw bytes)

---

## 6. Threading Model

### 6.1 Multithreaded Encoding

**Architecture:**
```
Main Thread
    ├── Stream Header
    ├── Worker Thread 0 → Block 0 → Output Queue
    ├── Worker Thread 1 → Block 1 → Output Queue
    ├── Worker Thread N → Block N → Output Queue
    └── Index + Stream Footer
```

**Key Structures:**

```c
typedef struct worker_thread_s {
    worker_state state;      // IDLE, RUN, FINISH, STOP, EXIT
    uint8_t *in;             // Input buffer (block_size bytes)
    size_t in_size;          // Data available in input
    lzma_outbuf *outbuf;     // Output buffer from queue
    lzma_next_coder block_encoder;
    lzma_filter filters[LZMA_FILTERS_MAX + 1];
    mythread_mutex mutex;
    mythread_cond cond;
    mythread thread_id;
} worker_thread;
```

**Output Queue:**
```c
typedef struct {
    lzma_outbuf *head;       // Next buffer to read
    lzma_outbuf *tail;       // Last buffer in queue
    lzma_outbuf *cache;      // Cached free buffers
    uint32_t bufs_in_use;
    uint32_t bufs_limit;     // 2 * threads
    uint64_t mem_in_use;
    mythread_mutex mutex;    // For thread-safe operations
} lzma_outq;
```

**Block Size Calculation:**
- Default: 3 × dictionary size or 1 MiB (whichever larger)
- Each thread needs: 3 × block_size bytes
- Memory = threads × (block_size × 3 + overhead)

**Actions Supported:**
- `LZMA_RUN` - Normal encoding
- `LZMA_FULL_FLUSH` - Flush all blocks, wait for completion
- `LZMA_FULL_BARRIER` - Start new block without waiting
- `LZMA_FINISH` - Finish stream

### 6.2 Multithreaded Decoding

**Architecture:**
```
Main Thread
    ├── Decode Stream Header
    ├── Decode Block Header → Worker Thread 0 → Output Queue
    ├── Decode Block Header → Worker Thread 1 → Output Queue
    └── Read from Output Queue → Application
```

**Requirements for Parallel Decoding:**
- Block Headers must contain Compressed Size and Uncompressed Size
- Without size info, falls back to single-threaded mode

**Partial Output Updates:**
- Worker threads can signal progress during decoding
- Enables smooth progress indicators
- Controlled via `lzma_outq_enable_partial_output()`

**Fail Fast Mode:**
- `LZMA_FAIL_FAST` flag returns errors immediately
- Default behavior: produce all output before error
- Trade-off: speed vs. reproducibility

### 6.3 Threading Primitives

**Platform Abstraction (`mythread.h`):**

| Platform | Implementation |
|----------|---------------|
| POSIX | pthreads with CLOCK_MONOTONIC |
| Windows Vista+ | Condition Variables |
| Windows 95/98/ME | Event-based emulation |
| Single-threaded | No-op stubs |

**Key Macros:**
```c
// Thread-safe mutex locking with RAII-like semantics
mythread_sync(mutex) {
    // Critical section
    if (error)
        break;  // Automatically unlocks
}

// One-time initialization
mythread_once(init_function);
```

---

## 7. I/O Handling

### 7.1 File I/O (xz tool)

**File Pair Structure:**
```c
typedef struct {
    const char *src_name;
    char *dest_name;
    int src_fd;
    int dest_fd;
#ifndef TUKLIB_DOSLIKE
    int dir_fd;          // Directory FD for fsync()
#endif
    struct stat src_st;
    struct stat dest_st;
    bool src_eof;
    bool flush_needed;
    // Sparse file handling
    bool dest_try_sparse;
    size_t dest_pending_sparse;
} file_pair;
```

**I/O Features:**
- Non-blocking I/O with `poll()` for signal handling
- Self-pipe trick for signal-safe interruption
- Sparse file detection/creation during decompression
- Atomic file replacement (rename after successful completion)
- File attribute preservation (owner, group, permissions, timestamps)
- Hard link detection (skip files with nlink > 1)
- Setuid/setgid/sticky bit handling

**Signal Handling:**
```c
// Self-pipe for signal-safe I/O interruption
static int user_abort_pipe[2];

void io_write_to_user_abort_pipe(void) {
    uint8_t b = '\0';
    write(user_abort_pipe[1], &b, 1);  // Signal handler writes
}

// io_wait() monitors both file FD and pipe FD via poll()
```

### 7.2 Buffer Copying

**Optimized Buffer Copy:**
```c
void lzma_bufcpy(const uint8_t *in, size_t *in_pos, size_t in_size,
                 uint8_t *out, size_t *out_pos, size_t out_size) {
    while (*in_pos < in_size && *out_pos < out_size)
        out[(*out_pos)++] = in[(*in_pos)++];
}
```

### 7.3 Stream Padding Handling

- Must be multiple of 4 bytes
- Must contain only null bytes
- Allows concatenating streams
- Parser must handle when seeking backwards

---

## 8. Command-Line Tools

### 8.1 xz Tool Architecture

**Main Components:**
- `main.c` - Entry point, argument parsing
- `args.c` - Command-line argument processing
- `coder.c` - Compression/decompression logic
- `file_io.c` - File handling
- `list.c` - `--list` mode implementation
- `signals.c` - Signal handling
- `hardware.c` - Hardware detection (CPU cores, memory)

**Operating Modes:**
| Mode | Flag | Description |
|------|------|-------------|
| Compress | `-z` (default) | Compress files |
| Decompress | `-d` | Decompress files |
| Test | `-t` | Test file integrity |
| List | `--list` | Show file information |

### 8.2 Hardware Detection

**CPU Core Detection:**
```c
uint32_t tuklib_cpucores(void);
// Uses: sysconf(_SC_NPROCESSORS_ONLN), getauxval(), or Windows API
```

**Physical Memory Detection:**
```c
uint64_t tuklib_physmem(void);
// Uses: sysconf(_SC_PHYS_PAGES), sysctl(), or Windows API
```

### 8.3 Memory Limit Calculation

**Default Settings:**
- Single-threaded: 50% of physical memory or 128 MiB minimum
- Multi-threaded: `physical_memory / threads` per thread
- Configurable via `--memory` flag

---

## 9. Memory Management

### 9.1 Custom Allocator Support

```c
typedef struct {
    void *(*alloc)(void *opaque, size_t nmemb, size_t size);
    void (*free)(void *opaque, void *ptr);
    void *opaque;
} lzma_allocator;
```

**Usage Notes:**
- Single-threaded: Can be changed during operation
- Multi-threaded: Must remain stable until `lzma_end()`
- Allocators must be thread-safe for MT mode
- Should not zero memory (performance + lazy allocation)

### 9.2 Memory Usage Estimation

**Encoder Memory:**
```c
uint64_t lzma_easy_encoder_memusage(uint32_t preset);
uint64_t lzma_raw_encoder_memusage(const lzma_filter *filters);
uint64_t lzma_stream_encoder_mt_memusage(const lzma_mt *options);
```

**Decoder Memory:**
```c
uint64_t lzma_easy_decoder_memusage(uint32_t preset);
uint64_t lzma_raw_decoder_memusage(const lzma_filter *filters);
```

**LZMA2 Memory Formula (approximate):**
```
Encoder: dictionary_size * (8-12) + constant_overhead
Decoder: dictionary_size + constant_overhead (~1-2 MiB)
```

### 9.3 Memory Limits

**Runtime Control:**
```c
lzma_memlimit_set(strm, new_limit);  // Set limit
lzma_memlimit_get(strm);              // Get current limit
```

**Behavior:**
- Encoder: Returns `LZMA_MEM_ERROR` if exceeded
- Decoder: Returns `LZMA_MEMLIMIT_ERROR`, can be increased and continued

---

## 10. Error Handling

### 10.1 Error Categories

| Category | Return Codes | Recovery |
|----------|-------------|----------|
| Success | `LZMA_OK`, `LZMA_STREAM_END` | Continue or finish |
| Warning | `LZMA_NO_CHECK`, `LZMA_GET_CHECK` | Continue normally |
| Recoverable | `LZMA_MEMLIMIT_ERROR`, `LZMA_BUF_ERROR` | Adjust and retry |
| Fatal | `LZMA_MEM_ERROR`, `LZMA_DATA_ERROR`, `LZMA_PROG_ERROR` | Cannot continue |

### 10.2 Error Propagation

Errors propagate up the coder chain:
```
Application
    └── lzma_code()
        └── stream_encoder.code()
            └── block_encoder.code()
                └── lzma2_encoder.code()
                    └── lzma_encoder.code()  ← Error origin
```

### 10.3 Thread Error Handling

**Worker Thread Errors:**
```c
static void worker_error(worker_thread *thr, lzma_ret ret) {
    mythread_sync(thr->coder->mutex) {
        if (thr->coder->thread_error == LZMA_OK)
            thr->coder->thread_error = ret;
        mythread_cond_signal(&thr->coder->cond);
    }
}
```

**Main Thread Detection:**
```c
mythread_sync(coder->mutex) {
    ret = coder->thread_error;
    if (ret != LZMA_OK) {
        threads_stop(coder, false);
        return ret;
    }
}
```

---

## 11. ABI Compatibility Considerations

### 11.1 Public API Stability

**Key Requirements for ABI Compatibility:**

1. **Structure Layout**: All public structs must maintain binary layout
2. **Function Signatures**: Parameters and return types must match exactly
3. **Calling Convention**: `LZMA_API_CALL` (typically `__cdecl` on Windows)
4. **Symbol Visibility**: Exported symbols must match exactly
5. **Enum Values**: All enum constants must remain unchanged

### 11.2 Version Symbols

**Symbol Versioning (Linux):**
```
liblzma_5.0 {
    global:
        lzma_*;
    local:
        *;
};
```

### 11.3 Reserved Fields

All public structs include reserved fields for future expansion:
```c
typedef struct {
    // ... current fields ...
    lzma_reserved_enum reserved_enum1;
    uint64_t reserved_int1;
    void *reserved_ptr1;
    // ... more reserved fields ...
} lzma_some_struct;
```

### 11.4 Key Exported Symbols

**Core Functions (must export):**
- `lzma_version_number()`, `lzma_version_string()`
- `lzma_code()`, `lzma_end()`
- `lzma_easy_encoder()`, `lzma_easy_decoder_memusage()`
- `lzma_stream_encoder()`, `lzma_stream_decoder()`
- `lzma_stream_encoder_mt()`, `lzma_stream_decoder_mt()`
- `lzma_auto_decoder()`, `lzma_alone_decoder()`
- `lzma_memusage()`, `lzma_memlimit_get()`, `lzma_memlimit_set()`
- `lzma_get_progress()`
- `lzma_check_is_supported()`, `lzma_get_check()`

**Filter Functions:**
- `lzma_lzma_preset()`, `lzma_options_lzma`
- `lzma_filter_flags_size()`, `lzma_filter_flags_encode()`
- All BCJ filter init functions
- Delta filter functions

**Container Functions:**
- `lzma_stream_header_encode()`, `lzma_stream_footer_encode()`
- `lzma_block_header_size()`, `lzma_block_header_encode()`
- `lzma_index_init()`, `lzma_index_append()`, `lzma_index_size()`

### 11.5 Rust Implementation Strategy

**Recommended Approach:**

1. **C Wrapper Layer**: Create a thin C wrapper around Rust core
   ```rust
   #[no_mangle]
   pub extern "C" fn lzma_code(strm: *mut lzma_stream, action: lzma_action) -> lzma_ret {
       // Wrapper calls into Rust implementation
   }
   ```

2. **FFI-Safe Structures**: Mirror C structs exactly
   ```rust
   #[repr(C)]
   pub struct lzma_stream {
       pub next_in: *const u8,
       pub avail_in: size_t,
       pub total_in: u64,
       // ... match C layout exactly ...
   }
   ```

3. **Symbol Versioning**: Use linker scripts for version symbols

4. **Testing**: Use existing xz test suite for validation

---

## Appendix A: Constants and Limits

```c
// Thread limits
#define LZMA_THREADS_MAX 16384

// Dictionary size limits
#define LZMA_DICT_SIZE_MIN 4096
#define LZMA_DICT_SIZE_MAX (UINT32_MAX)

// Filter chain limits  
#define LZMA_FILTERS_MAX 4

// VLI (Variable Length Integer) limits
#define LZMA_VLI_UNKNOWN UINT64_MAX
#define LZMA_VLI_MAX (UINT64_MAX / 2)

// Stream limits
#define LZMA_STREAM_HEADER_SIZE 12
#define LZMA_BLOCK_HEADER_SIZE_MAX 1024

// Match length limits
#define MATCH_LEN_MIN 2
#define MATCH_LEN_MAX 273

// Distance limits
#define DIST_STATES 4
#define FULL_DISTANCES 128
```

---

## Appendix B: Check Types

| ID | Name | Size | Description |
|----|------|------|-------------|
| 0x00 | None | 0 bytes | No integrity check |
| 0x01 | CRC32 | 4 bytes | CRC-32 (ISO 3309) |
| 0x04 | CRC64 | 8 bytes | CRC-64 (ECMA-182) |
| 0x0A | SHA-256 | 32 bytes | SHA-256 (FIPS 180-4) |

---

## Appendix C: Preset Levels

| Preset | Dictionary | Match Finder | Memory (enc) | Memory (dec) |
|--------|-----------|--------------|--------------|--------------|
| 0 | 64 KiB | HC3 | ~3 MiB | ~1 MiB |
| 1 | 1 MiB | HC3 | ~10 MiB | ~2 MiB |
| 2 | 2 MiB | HC3 | ~18 MiB | ~3 MiB |
| 3 | 4 MiB | HC4 | ~35 MiB | ~5 MiB |
| 4 | 16 MiB | HC4 | ~130 MiB | ~17 MiB |
| 5 | 32 MiB | HC4 | ~260 MiB | ~33 MiB |
| 6 | 64 MiB | HC4 | ~510 MiB | ~65 MiB |
| 7 | 64 MiB | BT4 | ~1.8 GiB | ~65 MiB |
| 8 | 128 MiB | BT4 | ~3.5 GiB | ~129 MiB |
| 9 | 256 MiB | BT4 | ~6.9 GiB | ~257 MiB |

---

## Appendix D: References

- [XZ Utils Home](https://tukaani.org/xz/)
- [XZ File Format Specification](https://tukaani.org/xz/xz-file-format.txt)
- [LZMA SDK](https://7-zip.org/sdk.html)
- [LZMA Wikipedia](https://en.wikipedia.org/wiki/LZMA)
- [Range Coding](https://en.wikipedia.org/wiki/Range_coding)

---

*Document Version: 1.0*
*Generated from XZ Utils Git commit: f3b5688159c60495f48db3942a36509671dfce89*
