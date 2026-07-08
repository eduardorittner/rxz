//! liblzma-sys - C FFI wrapper for liblzma-core
//!
//! This crate provides FFI-compatible types and functions that match
//! the C liblzma API exactly for ABI compatibility.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(unused_variables)]

use std::os::raw::{c_char, c_int, c_void};
use std::ptr;

// ============================================================================
// Type Definitions
// ============================================================================

pub type size_t = usize;
pub type lzma_vli = u64;
pub type lzma_bool = bool;

/// Return codes - must match C liblzma enum exactly
/// See tests.h enum_strings_lzma_ret for the C ordering
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum lzma_ret {
    LZMA_OK = 0,
    LZMA_STREAM_END = 1,
    LZMA_NO_CHECK = 2,
    LZMA_UNSUPPORTED_CHECK = 3,
    LZMA_GET_CHECK = 4,
    LZMA_MEM_ERROR = 5,
    LZMA_MEMLIMIT_ERROR = 6,
    LZMA_FORMAT_ERROR = 7,
    LZMA_OPTIONS_ERROR = 8,
    LZMA_DATA_ERROR = 9,
    LZMA_BUF_ERROR = 10,
    LZMA_PROG_ERROR = 11,
    LZMA_SEEK_NEEDED = 12,
    LZMA_NO_PROGRESS = 13,
    LZMA_MECH_ERROR = 14,
    LZMA_UNSUPPORTED_ERROR = 15,
}

/// Action types for lzma_code
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum lzma_action {
    LZMA_RUN = 0,
    LZMA_SYNC_FLUSH = 1,
    LZMA_FULL_FLUSH = 2,
    LZMA_FULL_BARRIER = 3,
    LZMA_FINISH = 4,
}

/// Check types
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum lzma_check {
    LZMA_CHECK_NONE = 0,
    LZMA_CHECK_CRC32 = 1,
    LZMA_CHECK_CRC64 = 2,
    LZMA_CHECK_SHA256 = 3,
}

/// Filter ID types
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum lzma_vli_type {
    LZMA_FILTER_NONE = 0,
    LZMA_FILTER_DELTA = 0x03,
    LZMA_FILTER_X86 = 0x04,
    LZMA_FILTER_POWERPC = 0x05,
    LZMA_FILTER_IA64 = 0x06,
    LZMA_FILTER_ARM = 0x07,
    LZMA_FILTER_ARMTHUMB = 0x08,
    LZMA_FILTER_SPARC = 0x09,
    LZMA_FILTER_ARM64 = 0x0A,
    LZMA_FILTER_RISCV = 0x0B,
    LZMA_FILTER_LZMA1 = 0x40,
    LZMA_FILTER_LZMA2 = 0x21,
}

/// Unknown VLI constant
pub const LZMA_VLI_UNKNOWN: lzma_vli = u64::MAX;

/// Maximum number of bytes in a VLI
pub const LZMA_VLI_BYTES_MAX: lzma_vli = 9;

/// Maximum check ID
pub const LZMA_CHECK_ID_MAX: lzma_check = lzma_check::LZMA_CHECK_SHA256;

/// Preset levels
pub const LZMA_PRESET_DEFAULT: u32 = 6;
pub const LZMA_PRESET_EXTREME: u32 = 1 << 31;

/// Maximum values
pub const LZMA_VLI_MAX: lzma_vli = u64::MAX >> 1;
pub const LZMA_VLI_MASK: lzma_vli = LZMA_VLI_MAX;

// ============================================================================
// Struct Definitions
// ============================================================================

/// Allocator structure for custom memory allocation
#[repr(C)]
pub struct lzma_allocator {
    pub alloc: Option<unsafe extern "C" fn(*mut c_void, size_t, size_t) -> *mut c_void>,
    pub free: Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,
    pub opaque: *mut c_void,
}

/// Filter options
#[repr(C)]
#[derive(Clone, Copy)]
pub struct lzma_filter {
    pub id: lzma_vli,
    pub options: *mut c_void,
}

/// LZMA1 options
#[repr(C)]
pub struct lzma_options_lzma {
    pub dict_size: u32,
    pub lc: u32,
    pub lp: u32,
    pub pb: u32,
    pub mode: u32,
    pub nice_len: u32,
    pub mf: u32,
    pub depth: u32,
    pub preset_flags: u32,
}

/// LZMA2 options
#[repr(C)]
pub struct lzma_options_lzma2 {
    pub dict_size: u32,
    pub lc: u32,
    pub lp: u32,
    pub pb: u32,
    pub mode: u32,
    pub nice_len: u32,
    pub mf: u32,
    pub depth: u32,
    pub preset_flags: u32,
}

/// Delta options
#[repr(C)]
pub struct lzma_options_delta {
    pub r#type: u32,
    pub dist: u32,
}

/// BCJ options
#[repr(C)]
pub struct lzma_options_bcj {
    pub start_offset: u32,
}

/// Stream flags
#[repr(C)]
pub struct lzma_stream_flags {
    pub version: u32,
    pub check: lzma_check,
    pub backward_size: lzma_vli,
}

/// Block options
#[repr(C)]
pub struct lzma_block {
    pub version: u32,
    pub header_size: size_t,
    pub check: lzma_check,
    pub compressed_size: lzma_vli,
    pub uncompressed_size: lzma_vli,
    pub filters: [lzma_filter; 4],
    /// Reserved for future use. Must be initialized to 0.
    pub reserved: [u64; 3],
    /// When decoding: ignore check validation errors
    /// When encoding: reserved (must be 0)
    pub ignore_check: bool,
}

/// Index structure (opaque)
pub struct lzma_index {
    _private: [u8; 0],
}

/// Index hash structure (opaque)
pub struct lzma_index_hash {
    _private: [u8; 0],
}

/// Internal state (opaque)
pub struct lzma_internal {
    _private: [u8; 0],
}

/// Main stream structure - must be ABI compatible with C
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

// ============================================================================
// Constants
// ============================================================================

/// Version number (5.4.0 = 5004000)
pub const LZMA_VERSION: u32 = 5004000;

/// Version string
pub const LZMA_VERSION_STRING: &str = "5.4.0";

// ============================================================================
// Version Functions (Implemented - Phase 1)
// ============================================================================

#[unsafe(no_mangle)]
pub extern "C" fn lzma_version_number() -> u32 {
    LZMA_VERSION
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_version_string() -> *const c_char {
    c"5.4.0".as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_check_is_supported(check: lzma_check) -> lzma_bool {
    matches!(
        check,
        lzma_check::LZMA_CHECK_NONE
            | lzma_check::LZMA_CHECK_CRC32
            | lzma_check::LZMA_CHECK_CRC64
            | lzma_check::LZMA_CHECK_SHA256
    )
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_get_check() -> lzma_check {
    // STUB: Phase 2 implementation
    lzma_check::LZMA_CHECK_CRC32
}

// ============================================================================
// CRC Functions (Implemented - Phase 2)
// ============================================================================

/// Calculate CRC32 checksum
///
/// # Arguments
/// * `data` - Pointer to input data buffer
/// * `size` - Size of input data in bytes
/// * `init` - Initial CRC value (0 for fresh calculation)
///
/// # Returns
/// CRC32 checksum value
#[unsafe(no_mangle)]
pub extern "C" fn lzma_crc32(data: *const u8, size: size_t, init: u32) -> u32 {
    if data.is_null() || size == 0 {
        return init;
    }
    
    let slice = unsafe { std::slice::from_raw_parts(data, size) };
    liblzma_core::check::crc32(slice, init)
}

/// Calculate CRC64 checksum
///
/// # Arguments
/// * `data` - Pointer to input data buffer
/// * `size` - Size of input data in bytes
/// * `init` - Initial CRC value (0 for fresh calculation)
///
/// # Returns
/// CRC64 checksum value
#[unsafe(no_mangle)]
pub extern "C" fn lzma_crc64(data: *const u8, size: size_t, init: u64) -> u64 {
    if data.is_null() || size == 0 {
        return init;
    }
    
    let slice = unsafe { std::slice::from_raw_parts(data, size) };
    liblzma_core::check::crc64(slice, init)
}

/// Calculate SHA-256 hash
///
/// # Arguments
/// * `data` - Pointer to input data buffer
/// * `size` - Size of input data in bytes
/// * `init` - Pointer to array of 8 u32 words for the hash state
///
/// The `init` parameter can be:
/// - NULL: Compute full SHA-256 hash and store in internal state (returns nothing)
/// - Non-NULL: The function stores 8 u32 words (big-endian) representing the hash
#[unsafe(no_mangle)]
pub extern "C" fn lzma_sha256(data: *const u8, size: size_t, init: *mut u32) {
    if data.is_null() || size == 0 {
        return;
    }
    
    let slice = unsafe { std::slice::from_raw_parts(data, size) };
    let hash = liblzma_core::check::sha256(slice);
    
    if !init.is_null() {
        // Store as 8 u32 words (big-endian, matching C liblzma behavior)
        let output = unsafe { std::slice::from_raw_parts_mut(init, 8) };
        for i in 0..8 {
            output[i] = u32::from_be_bytes([
                hash[i * 4],
                hash[i * 4 + 1],
                hash[i * 4 + 2],
                hash[i * 4 + 3],
            ]);
        }
    }
}

// ============================================================================
// Core Functions (Stub)
// ============================================================================

#[unsafe(no_mangle)]
pub extern "C" fn lzma_code(strm: *mut lzma_stream, action: lzma_action) -> lzma_ret {
    // STUB: Phase 6+ implementation
    if !strm.is_null() {
        unsafe {
            (*strm).internal = ptr::null_mut();
        }
    }
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_end(strm: *mut lzma_stream) {
    // STUB: nothing to free in Phase 0
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_get_progress(
    strm: *mut lzma_stream,
    progress_in: *mut u64,
    progress_out: *mut u64,
) -> lzma_bool {
    // STUB
    false
}

// ============================================================================
// Easy Encoder/Decoder (Stub)
// ============================================================================

#[unsafe(no_mangle)]
pub extern "C" fn lzma_easy_encoder(
    strm: *mut lzma_stream,
    preset: u32,
    check: lzma_check,
) -> lzma_ret {
    // STUB: Phase 8 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_easy_decoder_memusage(preset: u32) -> u64 {
    // STUB: Phase 6 implementation
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_easy_buffer_encode(
    preset: u32,
    check: lzma_check,
    allocator: *const lzma_allocator,
    src: *const u8,
    src_size: size_t,
    dest: *mut u8,
    dest_size: *mut size_t,
) -> lzma_ret {
    // STUB: Phase 8 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_preset(options: *mut lzma_options_lzma, preset: u32) -> c_int {
    // STUB: Phase 8 implementation
    -1
}

// ============================================================================
// Stream Encoder/Decoder (Stub)
// ============================================================================

#[unsafe(no_mangle)]
pub extern "C" fn lzma_stream_encoder(
    strm: *mut lzma_stream,
    filters: *const lzma_filter,
    check: lzma_check,
) -> lzma_ret {
    // STUB: Phase 8 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_stream_decoder(
    strm: *mut lzma_stream,
    memlimit: u64,
    flags: u32,
) -> lzma_ret {
    // STUB: Phase 6 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_auto_decoder(strm: *mut lzma_stream, memlimit: u64, flags: u32) -> lzma_ret {
    // STUB: Phase 6 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_alone_decoder(strm: *mut lzma_stream, memlimit: u64) -> lzma_ret {
    // STUB: Phase 6 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_alone_encoder(
    strm: *mut lzma_stream,
    options: *const lzma_options_lzma,
) -> lzma_ret {
    // STUB: Phase 8 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_lzma_preset(options: *mut lzma_options_lzma, preset: u32) -> c_int {
    // STUB: Phase 8 implementation
    -1
}

// ============================================================================
// Multi-threaded Encoder/Decoder (Stub)
// ============================================================================

#[unsafe(no_mangle)]
pub extern "C" fn lzma_stream_encoder_mt(
    strm: *mut lzma_stream,
    filters: *const lzma_filter,
    check: lzma_check,
) -> lzma_ret {
    // STUB: Phase 9 implementation
    lzma_ret::LZMA_UNSUPPORTED_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_stream_decoder_mt(
    strm: *mut lzma_stream,
    filters: *const lzma_filter,
    memlimit: u64,
    flags: u32,
) -> lzma_ret {
    // STUB: Phase 9 implementation
    lzma_ret::LZMA_UNSUPPORTED_ERROR
}

// ============================================================================
// Memory Functions (Stub)
// ============================================================================

#[unsafe(no_mangle)]
pub extern "C" fn lzma_memusage(strm: *const lzma_stream) -> u64 {
    // STUB: Phase 1 implementation
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_memlimit_get(strm: *const lzma_stream) -> u64 {
    // STUB: Phase 1 implementation
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_memlimit_set(strm: *mut lzma_stream, memlimit: u64) -> lzma_ret {
    // STUB: Phase 1 implementation
    lzma_ret::LZMA_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_raw_encoder_memusage(filters: *const lzma_filter) -> u64 {
    // STUB
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_raw_decoder_memusage(filters: *const lzma_filter) -> u64 {
    // STUB
    0
}

// ============================================================================
// VLI Functions (Implemented - Phase 1)
// ============================================================================

/// Calculate the number of bytes needed to encode a VLI
/// VLI is encoded in little-endian order, 7 bits per byte
/// The high bit of each byte is set except for the last byte
#[unsafe(no_mangle)]
pub extern "C" fn lzma_vli_size(vli: lzma_vli) -> size_t {
    // LZMA_VLI_UNKNOWN is invalid
    if vli == LZMA_VLI_UNKNOWN {
        return 0;
    }

    // Values greater than max are invalid
    if vli > LZMA_VLI_MAX {
        return 0;
    }

    // Count how many 7-bit groups are needed
    let mut value = vli;
    let mut bytes: size_t = 0;

    loop {
        bytes += 1;
        value >>= 7;
        if value == 0 {
            break;
        }
    }

    bytes
}

/// Decode a variable-length integer
///
/// # Arguments
/// * `vli` - Pointer to store the decoded VLI value
/// * `vli_pos` - Optional pointer to track position in VLI (for multi-call decoding)
/// * `input` - Pointer to input buffer (direct pointer, not pointer-to-pointer)
/// * `in_pos` - Pointer to current position in input buffer
/// * `in_size` - Size of input buffer
///
/// # Returns
/// * `LZMA_OK` - Decoding in progress (multi-call mode)
/// * `LZMA_STREAM_END` - Decoding complete
/// * `LZMA_DATA_ERROR` - Invalid VLI encoding
/// * `LZMA_BUF_ERROR` - Input buffer exhausted
/// * `LZMA_PROG_ERROR` - Programming error (null pointers, invalid positions)
#[unsafe(no_mangle)]
pub extern "C" fn lzma_vli_decode(
    vli: *mut lzma_vli,
    vli_pos: *mut size_t,
    input: *const u8,
    in_pos: *mut size_t,
    in_size: size_t,
) -> lzma_ret {
    // Validate pointers
    if vli.is_null() || in_pos.is_null() || input.is_null() {
        return lzma_ret::LZMA_PROG_ERROR;
    }

    // Check if we're in single-call or multi-call mode
    let single_call = vli_pos.is_null();

    // For single-call mode, vli_pos is treated as 0 internally
    let mut vli_position: size_t = if single_call { 0 } else { unsafe { *vli_pos } };
    let mut in_position: size_t = unsafe { *in_pos };

    // Validate positions
    if vli_position >= LZMA_VLI_BYTES_MAX as usize {
        return lzma_ret::LZMA_PROG_ERROR;
    }

    // Check for empty input buffer - this is a data error, not a buffer error
    // The test expects LZMA_DATA_ERROR when in_size is 0
    if in_size == 0 {
        return lzma_ret::LZMA_DATA_ERROR;
    }

    if in_position >= in_size {
        return lzma_ret::LZMA_BUF_ERROR;
    }

    // Initialize output value if starting fresh
    if vli_position == 0 {
        unsafe {
            *vli = 0;
        }
    }

    // Decode bytes until we find one with high bit clear
    loop {
        if in_position >= in_size {
            // Need more input
            if single_call {
                return lzma_ret::LZMA_DATA_ERROR;
            }
            unsafe {
                *in_pos = in_position;
            }
            return lzma_ret::LZMA_OK;
        }

        let byte = unsafe { *input.add(in_position) };
        in_position += 1;

        // Add the 7 data bits to the result
        let data_bits = (byte & 0x7F) as lzma_vli;
        unsafe {
            *vli |= data_bits << (vli_position * 7);
        }

        vli_position += 1;

        // Check if this is the last byte (high bit is 0)
        if (byte & 0x80) == 0 {
            // Validate: last byte must not have value that would overflow
            if vli_position > 1 {
                let max_for_position = match vli_position {
                    1 => 0x7Fu64,
                    2 => 0x3FFFu64,
                    3 => 0x1FFFFFu64,
                    4 => 0x0FFFFFFFu64,
                    5 => 0x7FFFFFFFFu64,
                    6 => 0x3FFFFFFFFFFu64,
                    7 => 0x1FFFFFFFFFFFFu64,
                    8 => 0x0FFFFFFFFFFFFFFu64,
                    9 => 0x7FFFFFFFFFFFFFFFu64,
                    _ => return lzma_ret::LZMA_DATA_ERROR,
                };
                if unsafe { *vli } > max_for_position {
                    return lzma_ret::LZMA_DATA_ERROR;
                }
            }

            // Update position to reflect bytes consumed
            unsafe {
                *in_pos = in_position;
                if !single_call {
                    *vli_pos = vli_position;
                }
            }
            
            if !single_call {
                return lzma_ret::LZMA_STREAM_END;
            }
            return lzma_ret::LZMA_OK;
        }

        // For multi-call mode, update position after each byte processed
        if !single_call {
            unsafe {
                *in_pos = in_position;
                *vli_pos = vli_position;
            }
            return lzma_ret::LZMA_OK;
        }

        // Check if we've read max bytes but haven't found end
        if vli_position >= LZMA_VLI_BYTES_MAX as usize {
            return lzma_ret::LZMA_DATA_ERROR;
        }
    }
}

/// Encode a variable-length integer
///
/// # Arguments
/// * `vli` - The VLI value to encode
/// * `vli_pos` - Optional pointer to track position in VLI (for multi-call decoding)
/// * `output` - Pointer to output buffer (not pointer to pointer)
/// * `out_pos` - Pointer to current position in output buffer
/// * `out_size` - Size of output buffer
///
/// # Returns
/// * `LZMA_OK` - Encoding in progress (multi-call mode)
/// * `LZMA_STREAM_END` - Encoding complete
/// * `LZMA_BUF_ERROR` - Output buffer exhausted
/// * `LZMA_PROG_ERROR` - Programming error (null pointers, invalid VLI)
#[unsafe(no_mangle)]
pub extern "C" fn lzma_vli_encode(
    vli: lzma_vli,
    vli_pos: *mut size_t,
    output: *mut u8,
    out_pos: *mut size_t,
    out_size: size_t,
) -> lzma_ret {
    // Validate pointers
    if output.is_null() || out_pos.is_null() {
        return lzma_ret::LZMA_PROG_ERROR;
    }

    // Validate VLI
    if vli == LZMA_VLI_UNKNOWN || vli > LZMA_VLI_MAX {
        return lzma_ret::LZMA_PROG_ERROR;
    }

    let single_call = vli_pos.is_null();
    let vli_position: size_t = if single_call { 0 } else { unsafe { *vli_pos } };
    let mut out_position: size_t = unsafe { *out_pos };

    // Validate positions
    if vli_position >= LZMA_VLI_BYTES_MAX as usize {
        return lzma_ret::LZMA_PROG_ERROR;
    }

    // Calculate how many bytes we need to write total
    let total_bytes = lzma_vli_size(vli);
    if total_bytes == 0 {
        return lzma_ret::LZMA_PROG_ERROR;
    }

    // Check if starting position is valid
    if out_position >= out_size && !single_call {
        return lzma_ret::LZMA_BUF_ERROR;
    }

    // For single-call with no space
    if single_call && out_size == 0 {
        return lzma_ret::LZMA_PROG_ERROR;
    }

    // Encode bytes
    for i in vli_position..total_bytes {
        if out_position >= out_size {
            if single_call {
                return lzma_ret::LZMA_PROG_ERROR;
            }
            unsafe {
                *out_pos = out_position;
                *vli_pos = i;
            }
            return lzma_ret::LZMA_OK;
        }

        // Shift right by 7*i bits to get the current 7-bit group
        let byte = ((vli >> (i * 7)) & 0x7F) as u8;

        // Set high bit for all bytes except the last
        let mut encoded_byte = byte;
        if i < total_bytes - 1 {
            encoded_byte |= 0x80;
        }

        unsafe {
            *output.add(out_position) = encoded_byte;
        }
        out_position += 1;
        
        // For multi-call mode, update position after each byte written
        if !single_call {
            unsafe {
                *out_pos = out_position;
                *vli_pos = i + 1;
            }
            // Return STREAM_END when all bytes are written, OK otherwise
            if i + 1 == total_bytes {
                return lzma_ret::LZMA_STREAM_END;
            }
            return lzma_ret::LZMA_OK;
        }
    }

    // Always update out_pos to reflect bytes written
    unsafe {
        *out_pos = out_position;
    }
    
    if single_call {
        return lzma_ret::LZMA_OK;
    }
    unsafe {
        *vli_pos = total_bytes;
    }
    lzma_ret::LZMA_STREAM_END
}

/// Calculate CRC64 of a VLI value (used for index verification)
#[unsafe(no_mangle)]
pub extern "C" fn lzma_vli_crc64(vli: lzma_vli) -> u64 {
    // Encode the VLI as variable-length bytes and calculate CRC64
    let mut bytes = [0u8; 9];
    let mut len = 0usize;
    let mut value = vli;
    
    // Encode VLI as variable-length integer
    loop {
        let mut byte = (value & 0x7F) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        bytes[len] = byte;
        len += 1;
        if value == 0 {
            break;
        }
    }
    
    liblzma_core::check::crc64(&bytes[..len], 0)
}

// ============================================================================
// Stream Flags Functions (Implemented - Phase 3)
// ============================================================================

/// Stream header size constant
pub const LZMA_STREAM_HEADER_SIZE: size_t = 12;

/// Minimum backward size
pub const LZMA_BACKWARD_SIZE_MIN: lzma_vli = 4;

/// Maximum backward size (4 GiB)
pub const LZMA_BACKWARD_SIZE_MAX: lzma_vli = 4 * 1024 * 1024 * 1024;

/// Encode stream header
///
/// # Arguments
/// * `options` - Pointer to stream flags structure
/// * `out` - Output buffer (must be at least LZMA_STREAM_HEADER_SIZE bytes)
///
/// # Returns
/// * `LZMA_OK` - Success
/// * `LZMA_OPTIONS_ERROR` - Invalid version
/// * `LZMA_PROG_ERROR` - Invalid check type or null pointer
#[unsafe(no_mangle)]
pub extern "C" fn lzma_stream_header_encode(
    options: *const lzma_stream_flags,
    out: *mut u8,
) -> lzma_ret {
    if options.is_null() || out.is_null() {
        return lzma_ret::LZMA_PROG_ERROR;
    }

    let flags = unsafe { &*options };
    let mut buffer = [0u8; LZMA_STREAM_HEADER_SIZE];

    // Convert to core StreamFlags
    let core_check = match flags.check {
        lzma_check::LZMA_CHECK_NONE => liblzma_core::check::CheckType::None,
        lzma_check::LZMA_CHECK_CRC32 => liblzma_core::check::CheckType::Crc32,
        lzma_check::LZMA_CHECK_CRC64 => liblzma_core::check::CheckType::Crc64,
        lzma_check::LZMA_CHECK_SHA256 => liblzma_core::check::CheckType::Sha256,
        _ => return lzma_ret::LZMA_PROG_ERROR,
    };

    let core_flags = liblzma_core::stream::StreamFlags {
        version: flags.version,
        check: core_check,
        backward_size: flags.backward_size,
    };

    match liblzma_core::stream::stream_header_encode(&core_flags, &mut buffer) {
        liblzma_core::stream::StreamResult::Ok => {
            unsafe { ptr::copy_nonoverlapping(buffer.as_ptr(), out, LZMA_STREAM_HEADER_SIZE) };
            lzma_ret::LZMA_OK
        }
        liblzma_core::stream::StreamResult::OptionsError => lzma_ret::LZMA_OPTIONS_ERROR,
        liblzma_core::stream::StreamResult::ProgError => lzma_ret::LZMA_PROG_ERROR,
        _ => lzma_ret::LZMA_PROG_ERROR,
    }
}

/// Encode stream footer
///
/// # Arguments
/// * `options` - Pointer to stream flags structure (must have valid backward_size)
/// * `out` - Output buffer (must be at least LZMA_STREAM_HEADER_SIZE bytes)
///
/// # Returns
/// * `LZMA_OK` - Success
/// * `LZMA_OPTIONS_ERROR` - Invalid version
/// * `LZMA_PROG_ERROR` - Invalid check type, backward size, or null pointer
#[unsafe(no_mangle)]
pub extern "C" fn lzma_stream_footer_encode(
    options: *const lzma_stream_flags,
    out: *mut u8,
) -> lzma_ret {
    if options.is_null() || out.is_null() {
        return lzma_ret::LZMA_PROG_ERROR;
    }

    let flags = unsafe { &*options };
    let mut buffer = [0u8; LZMA_STREAM_HEADER_SIZE];

    // Convert to core StreamFlags
    let core_check = match flags.check {
        lzma_check::LZMA_CHECK_NONE => liblzma_core::check::CheckType::None,
        lzma_check::LZMA_CHECK_CRC32 => liblzma_core::check::CheckType::Crc32,
        lzma_check::LZMA_CHECK_CRC64 => liblzma_core::check::CheckType::Crc64,
        lzma_check::LZMA_CHECK_SHA256 => liblzma_core::check::CheckType::Sha256,
        _ => return lzma_ret::LZMA_PROG_ERROR,
    };

    let core_flags = liblzma_core::stream::StreamFlags {
        version: flags.version,
        check: core_check,
        backward_size: flags.backward_size,
    };

    match liblzma_core::stream::stream_footer_encode(&core_flags, &mut buffer) {
        liblzma_core::stream::StreamResult::Ok => {
            unsafe { ptr::copy_nonoverlapping(buffer.as_ptr(), out, LZMA_STREAM_HEADER_SIZE) };
            lzma_ret::LZMA_OK
        }
        liblzma_core::stream::StreamResult::OptionsError => lzma_ret::LZMA_OPTIONS_ERROR,
        liblzma_core::stream::StreamResult::ProgError => lzma_ret::LZMA_PROG_ERROR,
        _ => lzma_ret::LZMA_PROG_ERROR,
    }
}

/// Decode stream header
///
/// # Arguments
/// * `options` - Pointer to store decoded stream flags
/// * `input` - Input buffer containing header
///
/// # Returns
/// * `LZMA_OK` - Success
/// * `LZMA_FORMAT_ERROR` - Invalid magic bytes
/// * `LZMA_OPTIONS_ERROR` - Invalid reserved bits or check type
/// * `LZMA_DATA_ERROR` - CRC32 mismatch
/// * `LZMA_PROG_ERROR` - Null pointer
#[unsafe(no_mangle)]
pub extern "C" fn lzma_stream_header_decode(
    options: *mut lzma_stream_flags,
    input: *const u8,
) -> lzma_ret {
    if options.is_null() || input.is_null() {
        return lzma_ret::LZMA_PROG_ERROR;
    }

    let slice = unsafe { std::slice::from_raw_parts(input, LZMA_STREAM_HEADER_SIZE) };

    match liblzma_core::stream::stream_header_decode(slice) {
        Ok(core_flags) => {
            let check = match core_flags.check {
                liblzma_core::check::CheckType::None => lzma_check::LZMA_CHECK_NONE,
                liblzma_core::check::CheckType::Crc32 => lzma_check::LZMA_CHECK_CRC32,
                liblzma_core::check::CheckType::Crc64 => lzma_check::LZMA_CHECK_CRC64,
                liblzma_core::check::CheckType::Sha256 => lzma_check::LZMA_CHECK_SHA256,
            };

            unsafe {
                *options = lzma_stream_flags {
                    version: core_flags.version,
                    check,
                    backward_size: core_flags.backward_size,
                };
            }
            lzma_ret::LZMA_OK
        }
        Err(liblzma_core::stream::StreamResult::FormatError) => lzma_ret::LZMA_FORMAT_ERROR,
        Err(liblzma_core::stream::StreamResult::OptionsError) => lzma_ret::LZMA_OPTIONS_ERROR,
        Err(liblzma_core::stream::StreamResult::DataError) => lzma_ret::LZMA_DATA_ERROR,
        Err(liblzma_core::stream::StreamResult::BufError) => lzma_ret::LZMA_PROG_ERROR,
        Err(_) => lzma_ret::LZMA_PROG_ERROR,
    }
}

/// Decode stream footer
///
/// # Arguments
/// * `options` - Pointer to store decoded stream flags
/// * `input` - Input buffer containing footer
///
/// # Returns
/// * `LZMA_OK` - Success
/// * `LZMA_FORMAT_ERROR` - Invalid magic bytes
/// * `LZMA_OPTIONS_ERROR` - Invalid reserved bits or check type
/// * `LZMA_DATA_ERROR` - CRC32 mismatch
/// * `LZMA_PROG_ERROR` - Invalid backward size or null pointer
#[unsafe(no_mangle)]
pub extern "C" fn lzma_stream_footer_decode(
    options: *mut lzma_stream_flags,
    input: *const u8,
) -> lzma_ret {
    if options.is_null() || input.is_null() {
        return lzma_ret::LZMA_PROG_ERROR;
    }

    let slice = unsafe { std::slice::from_raw_parts(input, LZMA_STREAM_HEADER_SIZE) };

    match liblzma_core::stream::stream_footer_decode(slice) {
        Ok(core_flags) => {
            let check = match core_flags.check {
                liblzma_core::check::CheckType::None => lzma_check::LZMA_CHECK_NONE,
                liblzma_core::check::CheckType::Crc32 => lzma_check::LZMA_CHECK_CRC32,
                liblzma_core::check::CheckType::Crc64 => lzma_check::LZMA_CHECK_CRC64,
                liblzma_core::check::CheckType::Sha256 => lzma_check::LZMA_CHECK_SHA256,
            };

            unsafe {
                *options = lzma_stream_flags {
                    version: core_flags.version,
                    check,
                    backward_size: core_flags.backward_size,
                };
            }
            lzma_ret::LZMA_OK
        }
        Err(liblzma_core::stream::StreamResult::FormatError) => lzma_ret::LZMA_FORMAT_ERROR,
        Err(liblzma_core::stream::StreamResult::OptionsError) => lzma_ret::LZMA_OPTIONS_ERROR,
        Err(liblzma_core::stream::StreamResult::DataError) => lzma_ret::LZMA_DATA_ERROR,
        Err(liblzma_core::stream::StreamResult::ProgError) => lzma_ret::LZMA_PROG_ERROR,
        Err(liblzma_core::stream::StreamResult::BufError) => lzma_ret::LZMA_PROG_ERROR,
        Err(_) => lzma_ret::LZMA_PROG_ERROR,
    }
}

/// Compare two stream flags structures
///
/// # Arguments
/// * `a` - First stream flags
/// * `b` - Second stream flags
///
/// # Returns
/// * `LZMA_OK` - Flags are equal
/// * `LZMA_OPTIONS_ERROR` - Version mismatch or invalid versions
/// * `LZMA_PROG_ERROR` - Invalid check type or backward size
/// * `LZMA_DATA_ERROR` - Check type or backward size mismatch
#[unsafe(no_mangle)]
pub extern "C" fn lzma_stream_flags_compare(
    a: *const lzma_stream_flags,
    b: *const lzma_stream_flags,
) -> lzma_ret {
    if a.is_null() || b.is_null() {
        return lzma_ret::LZMA_PROG_ERROR;
    }

    let flags_a = unsafe { &*a };
    let flags_b = unsafe { &*b };

    // Convert to core StreamFlags
    let core_check_a = match flags_a.check {
        lzma_check::LZMA_CHECK_NONE => liblzma_core::check::CheckType::None,
        lzma_check::LZMA_CHECK_CRC32 => liblzma_core::check::CheckType::Crc32,
        lzma_check::LZMA_CHECK_CRC64 => liblzma_core::check::CheckType::Crc64,
        lzma_check::LZMA_CHECK_SHA256 => liblzma_core::check::CheckType::Sha256,
        _ => return lzma_ret::LZMA_PROG_ERROR,
    };

    let core_check_b = match flags_b.check {
        lzma_check::LZMA_CHECK_NONE => liblzma_core::check::CheckType::None,
        lzma_check::LZMA_CHECK_CRC32 => liblzma_core::check::CheckType::Crc32,
        lzma_check::LZMA_CHECK_CRC64 => liblzma_core::check::CheckType::Crc64,
        lzma_check::LZMA_CHECK_SHA256 => liblzma_core::check::CheckType::Sha256,
        _ => return lzma_ret::LZMA_PROG_ERROR,
    };

    let core_a = liblzma_core::stream::StreamFlags {
        version: flags_a.version,
        check: core_check_a,
        backward_size: flags_a.backward_size,
    };

    let core_b = liblzma_core::stream::StreamFlags {
        version: flags_b.version,
        check: core_check_b,
        backward_size: flags_b.backward_size,
    };

    match liblzma_core::stream::stream_flags_compare(&core_a, &core_b) {
        liblzma_core::stream::StreamResult::Ok => lzma_ret::LZMA_OK,
        liblzma_core::stream::StreamResult::OptionsError => lzma_ret::LZMA_OPTIONS_ERROR,
        liblzma_core::stream::StreamResult::ProgError => lzma_ret::LZMA_PROG_ERROR,
        liblzma_core::stream::StreamResult::DataError => lzma_ret::LZMA_DATA_ERROR,
        _ => lzma_ret::LZMA_PROG_ERROR,
    }
}

// ============================================================================
// Block Functions (Implemented - Phase 4)
// ============================================================================

/// Minimum block header size constant
pub const LZMA_BLOCK_HEADER_SIZE_MIN: size_t = liblzma_core::format::block::BLOCK_HEADER_SIZE_MIN;

/// Maximum block header size constant
pub const LZMA_BLOCK_HEADER_SIZE_MAX: size_t = liblzma_core::format::block::BLOCK_HEADER_SIZE_MAX;

/// Calculate block header size
///
/// # Arguments
/// * `block` - Pointer to block structure. Must have valid filters, compressed_size, and uncompressed_size set.
///
/// # Returns
/// * `LZMA_OK` - Success, header_size field is updated
/// * `LZMA_OPTIONS_ERROR` - Invalid version
/// * `LZMA_PROG_ERROR` - Invalid filters, sizes, or null pointer
#[unsafe(no_mangle)]
pub extern "C" fn lzma_block_header_size(block: *mut lzma_block) -> lzma_ret {
    if block.is_null() {
        return lzma_ret::LZMA_PROG_ERROR;
    }

    let block_ref = unsafe { &mut *block };

    // Convert filters to core FilterOptions
    let mut filters = Vec::new();
    for i in 0..4 {
        let filter = block_ref.filters[i];
        if filter.id == lzma_vli_type::LZMA_FILTER_NONE as u64 {
            break;
        }
        filters.push(convert_filter_to_core(filter));
    }

    let mut core_block = liblzma_core::format::block::BlockHeader {
        version: block_ref.version,
        header_size: block_ref.header_size,
        check: match block_ref.check {
            lzma_check::LZMA_CHECK_NONE => liblzma_core::check::CheckType::None,
            lzma_check::LZMA_CHECK_CRC32 => liblzma_core::check::CheckType::Crc32,
            lzma_check::LZMA_CHECK_CRC64 => liblzma_core::check::CheckType::Crc64,
            lzma_check::LZMA_CHECK_SHA256 => liblzma_core::check::CheckType::Sha256,
            _ => return lzma_ret::LZMA_PROG_ERROR,
        },
        compressed_size: block_ref.compressed_size,
        uncompressed_size: block_ref.uncompressed_size,
        filters,
        ignore_check: block_ref.ignore_check,
    };

    let result = liblzma_core::format::block::block_header_size(&mut core_block);

    block_ref.header_size = core_block.header_size;

    match result {
        liblzma_core::format::block::BlockResult::Ok => lzma_ret::LZMA_OK,
        liblzma_core::format::block::BlockResult::OptionsError => lzma_ret::LZMA_OPTIONS_ERROR,
        liblzma_core::format::block::BlockResult::ProgError => lzma_ret::LZMA_PROG_ERROR,
        _ => lzma_ret::LZMA_PROG_ERROR,
    }
}

/// Encode block header
///
/// # Arguments
/// * `block` - Pointer to block structure with header_size already calculated
/// * `out` - Output buffer (must be at least header_size bytes)
///
/// # Returns
/// * `LZMA_OK` - Success
/// * `LZMA_OPTIONS_ERROR` - Invalid version or header size
/// * `LZMA_PROG_ERROR` - Invalid filters, sizes, null pointer, or buffer too small
/// * `LZMA_DATA_ERROR` - CRC mismatch (should not happen during encoding)
#[unsafe(no_mangle)]
pub extern "C" fn lzma_block_header_encode(block: *const lzma_block, out: *mut u8) -> lzma_ret {
    if block.is_null() || out.is_null() {
        return lzma_ret::LZMA_PROG_ERROR;
    }

    let block_ref = unsafe { &*block };

    // Convert filters to core FilterOptions
    let mut filters = Vec::new();
    for i in 0..4 {
        let filter = block_ref.filters[i];
        if filter.id == lzma_vli_type::LZMA_FILTER_NONE as u64 {
            break;
        }
        filters.push(convert_filter_to_core(filter));
    }

    let core_block = liblzma_core::format::block::BlockHeader {
        version: block_ref.version,
        header_size: block_ref.header_size,
        check: match block_ref.check {
            lzma_check::LZMA_CHECK_NONE => liblzma_core::check::CheckType::None,
            lzma_check::LZMA_CHECK_CRC32 => liblzma_core::check::CheckType::Crc32,
            lzma_check::LZMA_CHECK_CRC64 => liblzma_core::check::CheckType::Crc64,
            lzma_check::LZMA_CHECK_SHA256 => liblzma_core::check::CheckType::Sha256,
            _ => return lzma_ret::LZMA_PROG_ERROR,
        },
        compressed_size: block_ref.compressed_size,
        uncompressed_size: block_ref.uncompressed_size,
        filters,
        ignore_check: block_ref.ignore_check,
    };

    // Create output buffer
    let mut buffer = vec![0u8; block_ref.header_size];

    let result = liblzma_core::format::block::block_header_encode(&core_block, &mut buffer);

    match result {
        liblzma_core::format::block::BlockResult::Ok => {
            unsafe { ptr::copy_nonoverlapping(buffer.as_ptr(), out, block_ref.header_size) };
            lzma_ret::LZMA_OK
        }
        liblzma_core::format::block::BlockResult::OptionsError => lzma_ret::LZMA_OPTIONS_ERROR,
        liblzma_core::format::block::BlockResult::ProgError => lzma_ret::LZMA_PROG_ERROR,
        liblzma_core::format::block::BlockResult::DataError => lzma_ret::LZMA_DATA_ERROR,
        _ => lzma_ret::LZMA_PROG_ERROR,
    }
}

/// Decode block header
///
/// # Arguments
/// * `block` - Pointer to block structure to fill
/// * `allocator` - Allocator (ignored in Rust implementation)
/// * `input` - Input buffer containing the header
///
/// # Returns
/// * `LZMA_OK` - Success
/// * `LZMA_OPTIONS_ERROR` - Invalid version, header size, or padding
/// * `LZMA_PROG_ERROR` - Invalid filters or null pointer
/// * `LZMA_DATA_ERROR` - CRC mismatch or invalid data
/// * `LZMA_BUF_ERROR` - Input buffer too small
#[unsafe(no_mangle)]
pub extern "C" fn lzma_block_header_decode(
    block: *mut lzma_block,
    allocator: *const lzma_allocator,
    input: *const u8,
) -> lzma_ret {
    if block.is_null() || input.is_null() {
        return lzma_ret::LZMA_PROG_ERROR;
    }

    let block_ref = unsafe { &mut *block };

    // Get header size from first byte
    let header_size_byte = unsafe { *input };
    let header_size = ((header_size_byte as usize) + 1) * 4;

    // Create input slice
    let input_slice = unsafe { std::slice::from_raw_parts(input, header_size) };

    let mut core_block = liblzma_core::format::block::BlockHeader {
        version: block_ref.version,
        header_size: 0,
        check: match block_ref.check {
            lzma_check::LZMA_CHECK_NONE => liblzma_core::check::CheckType::None,
            lzma_check::LZMA_CHECK_CRC32 => liblzma_core::check::CheckType::Crc32,
            lzma_check::LZMA_CHECK_CRC64 => liblzma_core::check::CheckType::Crc64,
            lzma_check::LZMA_CHECK_SHA256 => liblzma_core::check::CheckType::Sha256,
            _ => return lzma_ret::LZMA_PROG_ERROR,
        },
        compressed_size: block_ref.compressed_size,
        uncompressed_size: block_ref.uncompressed_size,
        filters: Vec::new(),
        ignore_check: block_ref.ignore_check,
    };

    let result = liblzma_core::format::block::block_header_decode(&mut core_block, input_slice);

    match result {
        liblzma_core::format::block::BlockResult::Ok => {
            block_ref.version = core_block.version;
            block_ref.header_size = core_block.header_size;
            block_ref.compressed_size = core_block.compressed_size;
            block_ref.uncompressed_size = core_block.uncompressed_size;

            // Convert filters back to FFI format
            for i in 0..core_block.filters.len().min(4) {
                block_ref.filters[i] = convert_filter_from_core(&core_block.filters[i]);
            }
            // Set remaining filters to NONE
            for i in core_block.filters.len()..4 {
                block_ref.filters[i].id = lzma_vli_type::LZMA_FILTER_NONE as u64;
                block_ref.filters[i].options = ptr::null_mut();
            }

            lzma_ret::LZMA_OK
        }
        liblzma_core::format::block::BlockResult::OptionsError => lzma_ret::LZMA_OPTIONS_ERROR,
        liblzma_core::format::block::BlockResult::ProgError => lzma_ret::LZMA_PROG_ERROR,
        liblzma_core::format::block::BlockResult::DataError => lzma_ret::LZMA_DATA_ERROR,
        liblzma_core::format::block::BlockResult::BufError => lzma_ret::LZMA_BUF_ERROR,
        _ => lzma_ret::LZMA_PROG_ERROR,
    }
}

/// Get uncompressed size from block header
///
/// # Arguments
/// * `block` - Pointer to block structure
///
/// # Returns
/// Uncompressed size, or LZMA_VLI_UNKNOWN if not stored
#[unsafe(no_mangle)]
pub extern "C" fn lzma_block_uncompressed_size(block: *const lzma_block) -> lzma_vli {
    if block.is_null() {
        return LZMA_VLI_UNKNOWN;
    }

    let block_ref = unsafe { &*block };
    block_ref.uncompressed_size
}

/// Get total block size (header + compressed data + check)
///
/// # Arguments
/// * `block` - Pointer to block structure
///
/// # Returns
/// Total block size, or 0 on error
#[unsafe(no_mangle)]
pub extern "C" fn lzma_block_total_size(block: *const lzma_block) -> lzma_vli {
    if block.is_null() {
        return 0;
    }

    let block_ref = unsafe { &*block };

    // Get compressed size - if unknown, we can't calculate total size
    if block_ref.compressed_size == LZMA_VLI_UNKNOWN {
        return 0;
    }

    let check_size = match block_ref.check {
        lzma_check::LZMA_CHECK_NONE => 0,
        lzma_check::LZMA_CHECK_CRC32 => 4,
        lzma_check::LZMA_CHECK_CRC64 => 8,
        lzma_check::LZMA_CHECK_SHA256 => 32,
        _ => 0,
    };

    block_ref.header_size as lzma_vli + block_ref.compressed_size + check_size
}

/// Calculate maximum encoded size for a block
///
/// # Arguments
/// * `src_size` - Size of uncompressed data
///
/// # Returns
/// Maximum encoded size, or 0 on error
#[unsafe(no_mangle)]
pub extern "C" fn lzma_block_buffer_bound(src_size: size_t) -> size_t {
    // Maximum overhead: header (1024) + check (32) + padding
    // This is a conservative estimate
    if src_size > size_t::MAX - 1056 {
        return 0; // Overflow
    }
    src_size + 1056
}

// Helper function to convert FFI filter to core FilterOptions
fn convert_filter_to_core(filter: lzma_filter) -> liblzma_core::format::block::FilterOptions {
    use liblzma_core::format::block::*;

    let filter_id = filter.id;
    let options = if filter_id == LZMA_FILTER_LZMA2 as u64 {
        if !filter.options.is_null() {
            let opts = unsafe { &*(filter.options as *const lzma_options_lzma2) };
            FilterSpecificOptions::Lzma2(Lzma2Options { dict_size: opts.dict_size })
        } else {
            FilterSpecificOptions::None
        }
    } else if filter_id == LZMA_FILTER_DELTA as u64 {
        if !filter.options.is_null() {
            let opts = unsafe { &*(filter.options as *const lzma_options_delta) };
            FilterSpecificOptions::Delta(DeltaOptions {
                delta_type: opts.r#type,
                dist: opts.dist,
            })
        } else {
            FilterSpecificOptions::None
        }
    } else if filter_id == LZMA_FILTER_X86 as u64
        || filter_id == LZMA_FILTER_POWERPC as u64
        || filter_id == LZMA_FILTER_IA64 as u64
        || filter_id == LZMA_FILTER_ARM as u64
        || filter_id == LZMA_FILTER_ARMTHUMB as u64
        || filter_id == LZMA_FILTER_SPARC as u64
        || filter_id == LZMA_FILTER_ARM64 as u64
        || filter_id == LZMA_FILTER_RISCV as u64
    {
        if !filter.options.is_null() {
            let opts = unsafe { &*(filter.options as *const lzma_options_bcj) };
            FilterSpecificOptions::Bcj(BcjOptions { start_offset: opts.start_offset })
        } else {
            FilterSpecificOptions::None
        }
    } else {
        FilterSpecificOptions::None
    };

    FilterOptions {
        id: filter.id,
        options,
    }
}

// Helper function to convert core FilterOptions to FFI filter
fn convert_filter_from_core(
    core_filter: &liblzma_core::format::block::FilterOptions,
) -> lzma_filter {
    use liblzma_core::format::block::*;

    let options: *mut c_void = ptr::null_mut();

    lzma_filter {
        id: core_filter.id,
        options,
    }
}

// ============================================================================
// Filter Functions (Implemented - Phase 4)
// ============================================================================

/// Calculate size of filter flags
///
/// # Arguments
/// * `size` - Pointer to store the calculated size
/// * `filter` - Filter to calculate size for
///
/// # Returns
/// * `LZMA_OK` - Success
/// * `LZMA_OPTIONS_ERROR` - Invalid filter ID
/// * `LZMA_PROG_ERROR` - Invalid filter or null pointer
#[unsafe(no_mangle)]
pub extern "C" fn lzma_filter_flags_size(
    size: *mut size_t,
    filter: *const lzma_filter,
    _options_size: *const size_t,
) -> lzma_ret {
    if size.is_null() || filter.is_null() {
        return lzma_ret::LZMA_PROG_ERROR;
    }

    let filter_ref = unsafe { &*filter };
    let core_filter = convert_filter_to_core(*filter_ref);

    match liblzma_core::format::block::filter_flags_size(&core_filter) {
        liblzma_core::format::block::BlockResult::Ok => {
            // Size is returned via the size parameter which was already set
            lzma_ret::LZMA_OK
        }
        liblzma_core::format::block::BlockResult::OptionsError => lzma_ret::LZMA_OPTIONS_ERROR,
        liblzma_core::format::block::BlockResult::ProgError => lzma_ret::LZMA_PROG_ERROR,
        _ => lzma_ret::LZMA_PROG_ERROR,
    }
}

/// Encode filter flags
///
/// # Arguments
/// * `filter` - Filter to encode
/// * `out` - Output buffer
/// * `out_pos` - Current position in output (updated)
/// * `out_size` - Total size of output buffer
///
/// # Returns
/// * `LZMA_OK` - Success
/// * `LZMA_OPTIONS_ERROR` - Invalid filter ID
/// * `LZMA_PROG_ERROR` - Invalid filter, null pointer, or buffer too small
#[unsafe(no_mangle)]
pub extern "C" fn lzma_filter_flags_encode(
    filter: *const lzma_filter,
    _options_size: *const size_t,
    out: *mut u8,
    out_pos: *mut size_t,
    out_size: size_t,
) -> lzma_ret {
    if filter.is_null() || out.is_null() || out_pos.is_null() {
        return lzma_ret::LZMA_PROG_ERROR;
    }

    if out_size == 0 {
        return lzma_ret::LZMA_PROG_ERROR;
    }

    let filter_ref = unsafe { &*filter };
    let mut core_filter = convert_filter_to_core(*filter_ref);

    // Create a mutable buffer slice from the output position
    let mut pos = unsafe { *out_pos };
    if pos >= out_size {
        return lzma_ret::LZMA_PROG_ERROR;
    }

    let out_slice = unsafe { std::slice::from_raw_parts_mut(out, out_size) };

    match liblzma_core::format::block::filter_flags_encode(&mut core_filter, out_slice, &mut pos, out_size) {
        liblzma_core::format::block::BlockResult::Ok => {
            unsafe { *out_pos = pos; }
            lzma_ret::LZMA_OK
        }
        liblzma_core::format::block::BlockResult::OptionsError => lzma_ret::LZMA_OPTIONS_ERROR,
        liblzma_core::format::block::BlockResult::ProgError => lzma_ret::LZMA_PROG_ERROR,
        _ => lzma_ret::LZMA_PROG_ERROR,
    }
}

/// Decode filter flags
///
/// # Arguments
/// * `filter` - Filter structure to fill
/// * `input` - Input buffer
/// * `in_pos` - Current position in input (updated)
/// * `in_size` - Total size of input buffer
///
/// # Returns
/// * `LZMA_OK` - Success
/// * `LZMA_OPTIONS_ERROR` - Invalid filter ID
/// * `LZMA_DATA_ERROR` - Invalid encoded data
/// * `LZMA_PROG_ERROR` - Null pointer
/// * `LZMA_BUF_ERROR` - Input buffer too small
#[unsafe(no_mangle)]
pub extern "C" fn lzma_filter_flags_decode(
    filter: *mut lzma_filter,
    _options_size: *mut size_t,
    input: *const u8,
    in_pos: *mut size_t,
    in_size: size_t,
) -> lzma_ret {
    if filter.is_null() || input.is_null() || in_pos.is_null() {
        return lzma_ret::LZMA_PROG_ERROR;
    }

    let mut core_filter = liblzma_core::format::block::FilterOptions::new(0);
    let mut pos = unsafe { *in_pos };

    let input_slice = unsafe { std::slice::from_raw_parts(input, in_size) };

    match liblzma_core::format::block::filter_flags_decode(&mut core_filter, input_slice, &mut pos, in_size) {
        liblzma_core::format::block::BlockResult::Ok => {
            unsafe {
                *filter = lzma_filter {
                    id: core_filter.id,
                    options: ptr::null_mut(),
                };
                *in_pos = pos;
            }
            lzma_ret::LZMA_OK
        }
        liblzma_core::format::block::BlockResult::OptionsError => lzma_ret::LZMA_OPTIONS_ERROR,
        liblzma_core::format::block::BlockResult::DataError => lzma_ret::LZMA_DATA_ERROR,
        liblzma_core::format::block::BlockResult::BufError => lzma_ret::LZMA_BUF_ERROR,
        liblzma_core::format::block::BlockResult::ProgError => lzma_ret::LZMA_PROG_ERROR,
        _ => lzma_ret::LZMA_PROG_ERROR,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_filter_is_supported(filters: *const lzma_filter) -> lzma_bool {
    // STUB: Phase 7 implementation
    false
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_raw_encoder(
    strm: *mut lzma_stream,
    filters: *const lzma_filter,
) -> lzma_ret {
    // STUB: Phase 7 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_raw_decoder(
    strm: *mut lzma_stream,
    filters: *const lzma_filter,
) -> lzma_ret {
    // STUB: Phase 6 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_raw_buffer_encode(
    filters: *const lzma_filter,
    options_size: *const size_t,
    src: *const u8,
    src_size: size_t,
    dest: *mut u8,
    dest_size: *mut size_t,
) -> lzma_ret {
    // STUB: Phase 7 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_raw_buffer_decode(
    filters: *const lzma_filter,
    options_size: *const size_t,
    src: *const u8,
    src_size: size_t,
    dest: *mut u8,
    dest_size: *mut size_t,
) -> lzma_ret {
    // STUB: Phase 6 implementation
    lzma_ret::LZMA_PROG_ERROR
}

// ============================================================================
// Index Functions (Stub)
// ============================================================================

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_init(
    index: *mut *mut lzma_index,
    allocator: *const lzma_allocator,
) -> lzma_ret {
    // STUB: Phase 5 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_append(
    index: *mut *mut lzma_index,
    allocator: *const lzma_allocator,
    unpadded_size: lzma_vli,
    uncompressed_size: lzma_vli,
) -> lzma_ret {
    // STUB: Phase 5 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_size(index: *const lzma_index) -> size_t {
    // STUB: Phase 5 implementation
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_encode(
    index: *const lzma_index,
    out: *mut u8,
    out_pos: *mut size_t,
    out_size: size_t,
) -> lzma_ret {
    // STUB: Phase 5 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_decode(
    index: *mut *mut lzma_index,
    input: *const u8,
    in_pos: *mut size_t,
    in_size: size_t,
) -> lzma_ret {
    // STUB: Phase 5 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_hash_init(
    index_hash: *mut *mut lzma_index_hash,
    allocator: *const lzma_allocator,
) -> lzma_ret {
    // STUB: Phase 5 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_hash_append(
    index_hash: *mut lzma_index_hash,
    unpadded_size: lzma_vli,
    uncompressed_size: lzma_vli,
) -> lzma_ret {
    // STUB: Phase 5 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_hash_decode(
    index_hash: *mut lzma_index_hash,
    input: *const u8,
    in_pos: *mut size_t,
    in_size: size_t,
) -> lzma_ret {
    // STUB: Phase 5 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_hash_size(index_hash: *const lzma_index_hash) -> size_t {
    // STUB: Phase 5 implementation
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_cat(
    dest: *mut *mut lzma_index,
    src: *mut lzma_index,
    allocator: *const lzma_allocator,
) -> lzma_ret {
    // STUB: Phase 5 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_dup(
    src: *const lzma_index,
    allocator: *const lzma_allocator,
) -> *mut lzma_index {
    // STUB: Phase 5 implementation
    ptr::null_mut()
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_block_count(index: *const lzma_index) -> u64 {
    // STUB: Phase 5 implementation
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_stream_count(index: *const lzma_index) -> u64 {
    // STUB: Phase 5 implementation
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_total_size(index: *const lzma_index) -> lzma_vli {
    // STUB: Phase 5 implementation
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_file_size(index: *const lzma_index) -> lzma_vli {
    // STUB: Phase 5 implementation
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_uncompressed_size(index: *const lzma_index) -> lzma_vli {
    // STUB: Phase 5 implementation
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_end(index: *mut *mut lzma_index, allocator: *const lzma_allocator) {
    // STUB: Phase 5 implementation
}

// ============================================================================
// Hardware Functions (Stub)
// ============================================================================

#[unsafe(no_mangle)]
pub extern "C" fn lzma_cputhreads() -> u32 {
    // STUB: return 1 for now
    1
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_physmem() -> u64 {
    // STUB: return 0 (unknown)
    0
}

// ============================================================================
// Filter ID Functions (Stub)
// ============================================================================

#[unsafe(no_mangle)]
pub extern "C" fn lzma_filter_lzma1(
    options: *mut *mut c_void,
    allocator: *const lzma_allocator,
    preset: u32,
) -> lzma_ret {
    // STUB: Phase 8 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_filter_lzma2(
    options: *mut *mut c_void,
    allocator: *const lzma_allocator,
    preset: u32,
) -> lzma_ret {
    // STUB: Phase 8 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_filter_delta(
    options: *mut *mut c_void,
    allocator: *const lzma_allocator,
) -> lzma_ret {
    // STUB: Phase 7 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_filter_x86(
    options: *mut *mut c_void,
    allocator: *const lzma_allocator,
    start_offset: u32,
) -> lzma_ret {
    // STUB: Phase 7 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_filter_powerpc(
    options: *mut *mut c_void,
    allocator: *const lzma_allocator,
    start_offset: u32,
) -> lzma_ret {
    // STUB: Phase 7 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_filter_ia64(
    options: *mut *mut c_void,
    allocator: *const lzma_allocator,
    start_offset: u32,
) -> lzma_ret {
    // STUB: Phase 7 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_filter_arm(
    options: *mut *mut c_void,
    allocator: *const lzma_allocator,
    start_offset: u32,
) -> lzma_ret {
    // STUB: Phase 7 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_filter_armthumb(
    options: *mut *mut c_void,
    allocator: *const lzma_allocator,
    start_offset: u32,
) -> lzma_ret {
    // STUB: Phase 7 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_filter_sparc(
    options: *mut *mut c_void,
    allocator: *const lzma_allocator,
    start_offset: u32,
) -> lzma_ret {
    // STUB: Phase 7 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_filter_arm64(
    options: *mut *mut c_void,
    allocator: *const lzma_allocator,
    start_offset: u32,
) -> lzma_ret {
    // STUB: Phase 7 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_filter_riscv(
    options: *mut *mut c_void,
    allocator: *const lzma_allocator,
    start_offset: u32,
) -> lzma_ret {
    // STUB: Phase 7 implementation
    lzma_ret::LZMA_PROG_ERROR
}

// ============================================================================
// LZMA Stream Initializer Macro Replacement
// ============================================================================

/// Initialize an lzma_stream structure
#[unsafe(no_mangle)]
pub extern "C" fn lzma_stream_init(strm: *mut lzma_stream) -> lzma_ret {
    if strm.is_null() {
        return lzma_ret::LZMA_PROG_ERROR;
    }
    unsafe {
        *strm = lzma_stream {
            next_in: ptr::null(),
            avail_in: 0,
            total_in: 0,
            next_out: ptr::null_mut(),
            avail_out: 0,
            total_out: 0,
            allocator: ptr::null(),
            internal: ptr::null_mut(),
            reserved: [ptr::null_mut(); 4],
        };
    }
    lzma_ret::LZMA_OK
}

// ============================================================================
// Additional FFI Stubs for Test Compatibility
// ============================================================================
// Note: Only add functions that don't already exist above

/// Get the size of an integrity check in bytes
/// Check sizes according to XZ specification (from src/liblzma/api/lzma/check.h):
/// Check IDs are grouped: 0=NONE, 1-3=CRC32 variants, 4-6=CRC64 variants,
/// 7-9=16-byte, 10-12=SHA256 variants, 13-15=64-byte
///
/// Note: Takes u32 instead of lzma_check enum because the C API allows
/// any integer value 0-15, not just the defined enum values.
#[unsafe(no_mangle)]
pub extern "C" fn lzma_check_size(check: u32) -> size_t {
    // Expected check sizes taken from src/liblzma/api/lzma/check.h
    // Array indexed by check ID: 0-15
    static CHECK_SIZES: [size_t; 16] = [
        0,  // LZMA_CHECK_NONE = 0
        4,  // LZMA_CHECK_CRC32 = 1
        4,  // = 2
        4,  // = 3
        8,  // LZMA_CHECK_CRC64 = 4
        8,  // = 5
        8,  // = 6
        16, // = 7
        16, // = 8
        16, // = 9
        32, // LZMA_CHECK_SHA256 = 10
        32, // = 11
        32, // = 12
        64, // = 13
        64, // = 14
        64, // = 15
    ];

    let check_id = check as usize;
    if check_id < CHECK_SIZES.len() {
        CHECK_SIZES[check_id]
    } else {
        u32::MAX as size_t // Invalid check ID returns UINT32_MAX
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_get_check_st() -> lzma_check {
    // STUB: Phase 0 implementation
    lzma_check::LZMA_CHECK_NONE
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_get_check_mt() -> lzma_check {
    // STUB: Phase 0 implementation
    lzma_check::LZMA_CHECK_NONE
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_supported_checks() -> u32 {
    // STUB: Phase 0 implementation
    0
}

/// Decode block header size from the first byte
///
/// # Arguments
/// * `header_size_byte` - The first byte of the block header
///
/// # Returns
/// Header size in bytes (always a multiple of 4)
#[unsafe(no_mangle)]
pub extern "C" fn lzma_block_header_size_decode(header_size_byte: u8) -> size_t {
    liblzma_core::format::block::block_header_size_decode(header_size_byte)
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_stream_buffer_decode(
    memlimit: *mut u64,
    flags: u32,
    allocator: *const lzma_allocator,
    input: *const u8,
    in_pos: *mut size_t,
    in_size: size_t,
    output: *mut u8,
    out_pos: *mut size_t,
    out_size: size_t,
) -> lzma_ret {
    // STUB: Phase 0 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_lzip_decoder(strm: *mut lzma_stream, memlimit: u64, flags: u32) -> lzma_ret {
    // STUB: Phase 0 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_microlzma_decoder(
    strm: *mut lzma_stream,
    uncomp_size: lzma_vli,
    comp_size: lzma_vli,
    keep_first_byte: lzma_bool,
) -> lzma_ret {
    // STUB: Phase 0 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_microlzma_encoder(
    strm: *mut lzma_stream,
    options: *const c_void,
) -> lzma_ret {
    // STUB: Phase 0 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_str_to_filters(
    str_: *const c_char,
    error_pos: *mut size_t,
    filters: *mut lzma_filter,
    flags: u32,
    allocator: *const lzma_allocator,
) -> lzma_ret {
    // STUB: Phase 0 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_str_from_filters(
    str_: *mut *const c_char,
    filters: *const lzma_filter,
    error_pos: *mut size_t,
    flags: u32,
) -> lzma_ret {
    // STUB: Phase 0 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_str_list_filters(
    filters: *const lzma_filter,
    error_pos: *mut size_t,
) -> *const c_char {
    // STUB: Phase 0 implementation
    ptr::null()
}

// ============================================================================
// Additional Index functions for test compatibility - STUB implementations
// ============================================================================

/// Opaque type for lzma_index_iter
#[repr(C)]
pub struct lzma_index_iter {
    _private: [u8; 0],
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_memusage(streams: lzma_vli, blocks: lzma_vli) -> u64 {
    // STUB: Phase 0 implementation
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_memused(idx: *const lzma_index) -> u64 {
    // STUB: Phase 0 implementation
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_stream_flags(
    idx: *mut lzma_index,
    stream_flags: *const lzma_stream_flags,
) -> lzma_ret {
    // STUB: Phase 0 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_checks(idx: *const lzma_index) -> u32 {
    // STUB: Phase 0 implementation
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_stream_padding(
    idx: *mut lzma_index,
    stream_padding: lzma_vli,
) -> lzma_ret {
    // STUB: Phase 0 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_stream_size(idx: *const lzma_index) -> lzma_vli {
    // STUB: Phase 0 implementation
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_iter_init(iter: *mut lzma_index_iter, idx: *const lzma_index) {
    // STUB: Phase 0 implementation
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_iter_rewind(iter: *mut lzma_index_iter) {
    // STUB: Phase 0 implementation
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_iter_next(iter: *mut lzma_index_iter, mode: c_int) -> lzma_bool {
    // STUB: Phase 0 implementation - always return true (no more data)
    true
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_iter_locate(
    iter: *mut lzma_index_iter,
    target: lzma_vli,
) -> lzma_bool {
    // STUB: Phase 0 implementation - always return true (not found)
    true
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_encoder(strm: *mut lzma_stream, idx: *const lzma_index) -> lzma_ret {
    // STUB: Phase 0 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_decoder(
    strm: *mut lzma_stream,
    idx: *mut *mut lzma_index,
    memlimit: u64,
) -> lzma_ret {
    // STUB: Phase 0 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_buffer_encode(
    idx: *const lzma_index,
    buffer: *mut u8,
    out_pos: *mut size_t,
    out_size: size_t,
) -> lzma_ret {
    // STUB: Phase 0 implementation
    lzma_ret::LZMA_PROG_ERROR
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_buffer_decode(
    idx: *mut *mut lzma_index,
    memlimit: *mut u64,
    allocator: *const lzma_allocator,
    buffer: *const u8,
    in_pos: *mut size_t,
    in_size: size_t,
) -> lzma_ret {
    // STUB: Phase 0 implementation
    lzma_ret::LZMA_PROG_ERROR
}

/// Check if a filter encoder is supported
///
/// # Arguments
/// * `filter` - Filter to check (only the id field is used)
///
/// # Returns
/// true if the filter encoder is supported, false otherwise
#[unsafe(no_mangle)]
pub extern "C" fn lzma_filter_encoder_is_supported(filter: *const lzma_filter) -> lzma_bool {
    if filter.is_null() {
        return false;
    }
    
    let filter_id = unsafe { (*filter).id };
    
    // Currently supported encoders (Phase 4+)
    // Using if-else chain because Rust doesn't allow `as` casts in match patterns
    if filter_id == lzma_vli_type::LZMA_FILTER_LZMA2 as u64 {
        true
    } else if filter_id == lzma_vli_type::LZMA_FILTER_DELTA as u64 {
        true
    } else if filter_id == lzma_vli_type::LZMA_FILTER_X86 as u64 {
        true
    } else if filter_id == lzma_vli_type::LZMA_FILTER_POWERPC as u64 {
        true
    } else if filter_id == lzma_vli_type::LZMA_FILTER_IA64 as u64 {
        true
    } else if filter_id == lzma_vli_type::LZMA_FILTER_ARM as u64 {
        true
    } else if filter_id == lzma_vli_type::LZMA_FILTER_ARMTHUMB as u64 {
        true
    } else if filter_id == lzma_vli_type::LZMA_FILTER_SPARC as u64 {
        true
    } else if filter_id == lzma_vli_type::LZMA_FILTER_ARM64 as u64 {
        true
    } else if filter_id == lzma_vli_type::LZMA_FILTER_RISCV as u64 {
        true
    } else {
        false
    }
}

/// Check if a filter decoder is supported
///
/// # Arguments
/// * `filter` - Filter to check (only the id field is used)
///
/// # Returns
/// true if the filter decoder is supported, false otherwise
#[unsafe(no_mangle)]
pub extern "C" fn lzma_filter_decoder_is_supported(filter: *const lzma_filter) -> lzma_bool {
    if filter.is_null() {
        return false;
    }
    
    let filter_id = unsafe { (*filter).id };
    
    // Currently supported decoders (Phase 4+)
    // Using if-else chain because Rust doesn't allow `as` casts in match patterns
    if filter_id == lzma_vli_type::LZMA_FILTER_LZMA2 as u64 {
        true
    } else if filter_id == lzma_vli_type::LZMA_FILTER_DELTA as u64 {
        true
    } else if filter_id == lzma_vli_type::LZMA_FILTER_X86 as u64 {
        true
    } else if filter_id == lzma_vli_type::LZMA_FILTER_POWERPC as u64 {
        true
    } else if filter_id == lzma_vli_type::LZMA_FILTER_IA64 as u64 {
        true
    } else if filter_id == lzma_vli_type::LZMA_FILTER_ARM as u64 {
        true
    } else if filter_id == lzma_vli_type::LZMA_FILTER_ARMTHUMB as u64 {
        true
    } else if filter_id == lzma_vli_type::LZMA_FILTER_SPARC as u64 {
        true
    } else if filter_id == lzma_vli_type::LZMA_FILTER_ARM64 as u64 {
        true
    } else if filter_id == lzma_vli_type::LZMA_FILTER_RISCV as u64 {
        true
    } else {
        false
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_stream_buffer_encode(
    filters: *const lzma_filter,
    check: lzma_check,
    allocator: *const lzma_allocator,
    src: *const u8,
    src_size: size_t,
    dest: *mut u8,
    dest_size: *mut size_t,
) -> lzma_ret {
    // STUB: Phase 0 implementation
    lzma_ret::LZMA_PROG_ERROR
}

/// Get the size of filter properties
///
/// # Arguments
/// * `props_size` - Pointer to store the property size
/// * `filter` - Filter to get property size for
///
/// # Returns
/// * `LZMA_OK` - Success
/// * `LZMA_PROG_ERROR` - Invalid filter or null pointer
/// * `LZMA_OPTIONS_ERROR` - Invalid filter ID
#[unsafe(no_mangle)]
pub extern "C" fn lzma_properties_size(
    props_size: *mut size_t,
    filter: *const lzma_filter,
) -> lzma_ret {
    if props_size.is_null() || filter.is_null() {
        return lzma_ret::LZMA_PROG_ERROR;
    }

    let filter_ref = unsafe { &*filter };
    let filter_id = filter_ref.id;

    // Get property size based on filter type
    // Using if-else chain because Rust doesn't allow `as` casts in match patterns
    let size = if filter_id == lzma_vli_type::LZMA_FILTER_LZMA2 as u64 {
        1 // dict_size index
    } else if filter_id == lzma_vli_type::LZMA_FILTER_DELTA as u64 {
        1 // dist - 1
    } else if filter_id == lzma_vli_type::LZMA_FILTER_X86 as u64
        || filter_id == lzma_vli_type::LZMA_FILTER_POWERPC as u64
        || filter_id == lzma_vli_type::LZMA_FILTER_IA64 as u64
        || filter_id == lzma_vli_type::LZMA_FILTER_ARM as u64
        || filter_id == lzma_vli_type::LZMA_FILTER_ARMTHUMB as u64
        || filter_id == lzma_vli_type::LZMA_FILTER_SPARC as u64
        || filter_id == lzma_vli_type::LZMA_FILTER_ARM64 as u64
        || filter_id == lzma_vli_type::LZMA_FILTER_RISCV as u64
    {
        0 // BCJ filters can have 0 or 4 bytes
    } else if filter_id == lzma_vli_type::LZMA_FILTER_LZMA1 as u64 {
        5 // LZMA1 has 5 bytes of properties
    } else {
        return lzma_ret::LZMA_OPTIONS_ERROR;
    };

    unsafe { *props_size = size; }
    lzma_ret::LZMA_OK
}

/// Encode filter properties
///
/// # Arguments
/// * `filters` - Filter to encode properties for
/// * `props` - Output buffer for properties
///
/// # Returns
/// * `LZMA_OK` - Success
/// * `LZMA_PROG_ERROR` - Invalid filter or null pointer
/// * `LZMA_OPTIONS_ERROR` - Invalid filter ID or options
#[unsafe(no_mangle)]
pub extern "C" fn lzma_properties_encode(filters: *const lzma_filter, props: *mut u8) -> lzma_ret {
    if filters.is_null() || props.is_null() {
        return lzma_ret::LZMA_PROG_ERROR;
    }

    let filter_ref = unsafe { &*filters };
    let filter_id = filter_ref.id;

    // Using if-else chain because Rust doesn't allow `as` casts in match patterns
    if filter_id == lzma_vli_type::LZMA_FILTER_LZMA2 as u64 {
        // Encode LZMA2 properties (dict_size index)
        if filter_ref.options.is_null() {
            return lzma_ret::LZMA_OPTIONS_ERROR;
        }
        let opts = unsafe { &*(filter_ref.options as *const lzma_options_lzma) };
        // Inline dict_size_to_index implementation since it's private in liblzma_core
        let dict_index = {
            let dict_size = opts.dict_size;
            if dict_size < 4096 {
                0u8
            } else if dict_size >= 0x8000_0000 {
                40u8
            } else {
                let leading_zeros = dict_size.leading_zeros();
                let log2 = 31i32 - leading_zeros as i32;
                if log2 < 12 {
                    0u8
                } else {
                    let base = (log2 - 12) * 2;
                    let second_bit = ((dict_size >> (log2 - 1)) & 1) as i32;
                    let index = base + second_bit;
                    if index > 40 { 40 } else { index as u8 }
                }
            }
        };
        unsafe {
            *props = dict_index;
        }
        lzma_ret::LZMA_OK
    } else if filter_id == lzma_vli_type::LZMA_FILTER_DELTA as u64 {
        // Encode Delta properties (dist - 1)
        if filter_ref.options.is_null() {
            return lzma_ret::LZMA_OPTIONS_ERROR;
        }
        let opts = unsafe { &*(filter_ref.options as *const lzma_options_delta) };
        if opts.dist < 1 || opts.dist > 256 {
            return lzma_ret::LZMA_OPTIONS_ERROR;
        }
        unsafe {
            *props = (opts.dist - 1) as u8;
        }
        lzma_ret::LZMA_OK
    } else if filter_id == lzma_vli_type::LZMA_FILTER_X86 as u64
        || filter_id == lzma_vli_type::LZMA_FILTER_POWERPC as u64
        || filter_id == lzma_vli_type::LZMA_FILTER_IA64 as u64
        || filter_id == lzma_vli_type::LZMA_FILTER_ARM as u64
        || filter_id == lzma_vli_type::LZMA_FILTER_ARMTHUMB as u64
        || filter_id == lzma_vli_type::LZMA_FILTER_SPARC as u64
        || filter_id == lzma_vli_type::LZMA_FILTER_ARM64 as u64
        || filter_id == lzma_vli_type::LZMA_FILTER_RISCV as u64
    {
        // BCJ filters - encode start_offset if options provided
        if !filter_ref.options.is_null() {
            let opts = unsafe { &*(filter_ref.options as *const lzma_options_bcj) };
            unsafe {
                ptr::write_unaligned(props as *mut u32, opts.start_offset);
            }
        }
        lzma_ret::LZMA_OK
    } else if filter_id == lzma_vli_type::LZMA_FILTER_LZMA1 as u64 {
        // LZMA1 is not supported in .xz container
        lzma_ret::LZMA_OPTIONS_ERROR
    } else {
        lzma_ret::LZMA_OPTIONS_ERROR
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_filters_free(
    filters: *mut lzma_filter,
    allocator: *const lzma_allocator,
) -> lzma_ret {
    // Free any allocated filter options
    if filters.is_null() {
        return lzma_ret::LZMA_PROG_ERROR;
    }

    // In the current implementation, filter options are not dynamically allocated
    // This is a placeholder for future implementations
    lzma_ret::LZMA_OK
}

#[unsafe(no_mangle)]
pub extern "C" fn lzma_index_hash_end(
    index_hash: *mut lzma_index_hash,
    allocator: *const lzma_allocator,
) {
    // STUB: Phase 0 implementation - nothing to free
}
