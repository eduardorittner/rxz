//! Stream encoder/decoder for XZ format
//!
//! This module provides stream header/footer encoding and decoding,
//! as well as stream flags comparison.

use crate::check::{crc32, CheckType};

/// Stream header/footer size in bytes
pub const STREAM_HEADER_SIZE: usize = 12;

/// Stream flags field size in bytes
pub const STREAM_FLAGS_SIZE: usize = 2;

/// Minimum backward size (4 bytes)
pub const BACKWARD_SIZE_MIN: u64 = 4;

/// Maximum backward size (4 GiB)
pub const BACKWARD_SIZE_MAX: u64 = 4 * 1024 * 1024 * 1024;

/// Magic bytes for XZ stream header: FD 37 7A 58 5A 00
pub const HEADER_MAGIC: [u8; 6] = [0xFD, 0x37, 0x7A, 0x58, 0x5A, 0x00];

/// Magic bytes for XZ stream footer: 59 5A
pub const FOOTER_MAGIC: [u8; 2] = [0x59, 0x5A];

/// Stream flags structure
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamFlags {
    /// Version (must be 0)
    pub version: u32,
    /// Check type
    pub check: CheckType,
    /// Backward size (used only for footer)
    pub backward_size: u64,
}

impl Default for StreamFlags {
    fn default() -> Self {
        Self {
            version: 0,
            check: CheckType::None,
            backward_size: BACKWARD_SIZE_MIN,
        }
    }
}

impl StreamFlags {
    /// Create new stream flags with the given check type
    pub fn new(check: CheckType) -> Self {
        Self {
            version: 0,
            check,
            backward_size: BACKWARD_SIZE_MIN,
        }
    }

    /// Validate the check type
    pub fn is_valid_check(&self) -> bool {
        matches!(
            self.check,
            CheckType::None | CheckType::Crc32 | CheckType::Crc64 | CheckType::Sha256
        )
    }

    /// Validate the version
    pub fn is_valid_version(&self) -> bool {
        self.version == 0
    }

    /// Validate the backward size
    pub fn is_valid_backward_size(&self) -> bool {
        self.backward_size == BACKWARD_SIZE_MIN
            || (self.backward_size >= BACKWARD_SIZE_MIN
                && self.backward_size <= BACKWARD_SIZE_MAX
                && self.backward_size % 4 == 0)
    }
}

/// Result type for stream operations
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamResult {
    Ok,
    StreamEnd,
    FormatError,
    DataError,
    OptionsError,
    ProgError,
    BufError,
}

impl StreamResult {
    /// Convert to Result<(), StreamResult> - Ok variant maps to Ok(()), errors map to Err
    pub fn into_result(self) -> Result<(), StreamResult> {
        match self {
            StreamResult::Ok | StreamResult::StreamEnd => Ok(()),
            _ => Err(self),
        }
    }

    /// Unwrap the result, panicking if it's an error
    pub fn unwrap(self) {
        if !matches!(self, StreamResult::Ok | StreamResult::StreamEnd) {
            panic!("StreamResult::unwrap() called on error: {:?}", self);
        }
    }
}

impl From<StreamResult> for i32 {
    fn from(result: StreamResult) -> i32 {
        match result {
            StreamResult::Ok => 0,
            StreamResult::StreamEnd => 1,
            StreamResult::FormatError => 7,
            StreamResult::DataError => 10,
            StreamResult::OptionsError => 8,
            StreamResult::ProgError => 11,
            StreamResult::BufError => 5,
        }
    }
}

/// Encode stream header to buffer
///
/// # Arguments
/// * `flags` - Stream flags to encode
/// * `out` - Output buffer (must be at least STREAM_HEADER_SIZE bytes)
///
/// # Returns
/// * `StreamResult::Ok` - Success
/// * `StreamResult::OptionsError` - Invalid version
/// * `StreamResult::ProgError` - Invalid check type or null buffer
pub fn stream_header_encode(flags: &StreamFlags, out: &mut [u8]) -> StreamResult {
    if out.len() < STREAM_HEADER_SIZE {
        return StreamResult::ProgError;
    }

    // Validate version
    if !flags.is_valid_version() {
        return StreamResult::OptionsError;
    }

    // Validate check type
    if !flags.is_valid_check() {
        return StreamResult::ProgError;
    }

    // Write header magic bytes
    out[0..6].copy_from_slice(&HEADER_MAGIC);

    // Write stream flags (2 bytes)
    // First byte is always 0 (reserved)
    // Second byte contains check ID in lower 4 bits
    out[6] = 0x00;
    out[7] = flags.check as u8;

    // Calculate CRC32 of stream flags
    let crc = crc32(&out[6..8], 0);

    // Write CRC32 (little-endian)
    out[8..12].copy_from_slice(&crc.to_le_bytes());

    StreamResult::Ok
}

/// Decode stream header from buffer
///
/// # Arguments
/// * `input` - Input buffer containing header
///
/// # Returns
/// * `Ok(StreamFlags)` - Successfully decoded flags
/// * `StreamResult::FormatError` - Invalid magic bytes
/// * `StreamResult::OptionsError` - Invalid reserved bits or check type
/// * `StreamResult::DataError` - CRC32 mismatch
pub fn stream_header_decode(input: &[u8]) -> Result<StreamFlags, StreamResult> {
    if input.len() < STREAM_HEADER_SIZE {
        return Err(StreamResult::BufError);
    }

    // Check magic bytes
    if input[0..6] != HEADER_MAGIC {
        return Err(StreamResult::FormatError);
    }

    // Check reserved byte (must be 0)
    if input[6] != 0x00 {
        return Err(StreamResult::OptionsError);
    }

    // Extract check type
    let check_byte = input[7];

    // Check that upper 4 bits are zero
    if (check_byte & 0xF0) != 0 {
        return Err(StreamResult::OptionsError);
    }

    let check = match check_byte & 0x0F {
        0 => CheckType::None,
        1 => CheckType::Crc32,
        2 => CheckType::Crc64,
        3 => CheckType::Sha256,
        _ => return Err(StreamResult::OptionsError),
    };

    // Verify CRC32
    let stored_crc = u32::from_le_bytes([input[8], input[9], input[10], input[11]]);
    let calculated_crc = crc32(&input[6..8], 0);

    if stored_crc != calculated_crc {
        return Err(StreamResult::DataError);
    }

    Ok(StreamFlags {
        version: 0,
        check,
        backward_size: u64::MAX, // LZMA_VLI_UNKNOWN for header
    })
}

/// Encode stream footer to buffer
///
/// # Arguments
/// * `flags` - Stream flags to encode (must have valid backward_size)
/// * `out` - Output buffer (must be at least STREAM_HEADER_SIZE bytes)
///
/// # Returns
/// * `StreamResult::Ok` - Success
/// * `StreamResult::OptionsError` - Invalid version
/// * `StreamResult::ProgError` - Invalid check type, backward size, or null buffer
pub fn stream_footer_encode(flags: &StreamFlags, out: &mut [u8]) -> StreamResult {
    if out.len() < STREAM_HEADER_SIZE {
        return StreamResult::ProgError;
    }

    // Validate version
    if !flags.is_valid_version() {
        return StreamResult::OptionsError;
    }

    // Validate check type
    if !flags.is_valid_check() {
        return StreamResult::ProgError;
    }

    // Validate backward size
    if !flags.is_valid_backward_size() {
        return StreamResult::ProgError;
    }

    // Calculate backward size value (stored as (size / 4) - 1)
    let backward_size_encoded = (flags.backward_size / 4 - 1) as u32;

    // Write CRC32 placeholder (will be calculated last)
    // Bytes 0-3: CRC32

    // Write backward size (little-endian)
    out[4..8].copy_from_slice(&backward_size_encoded.to_le_bytes());

    // Write stream flags
    out[8] = 0x00; // Reserved byte
    out[9] = flags.check as u8;

    // Write footer magic
    out[10..12].copy_from_slice(&FOOTER_MAGIC);

    // Calculate CRC32 of bytes 4-11 (backward size + stream flags + magic)
    let crc = crc32(&out[4..12], 0);

    // Write CRC32 (little-endian)
    out[0..4].copy_from_slice(&crc.to_le_bytes());

    StreamResult::Ok
}

/// Decode stream footer from buffer
///
/// # Arguments
/// * `input` - Input buffer containing footer
///
/// # Returns
/// * `Ok(StreamFlags)` - Successfully decoded flags
/// * `StreamResult::FormatError` - Invalid magic bytes
/// * `StreamResult::OptionsError` - Invalid reserved bits or check type
/// * `StreamResult::DataError` - CRC32 mismatch
/// * `StreamResult::ProgError` - Invalid backward size
pub fn stream_footer_decode(input: &[u8]) -> Result<StreamFlags, StreamResult> {
    if input.len() < STREAM_HEADER_SIZE {
        return Err(StreamResult::BufError);
    }

    // Check magic bytes (at the end)
    if input[10..12] != FOOTER_MAGIC {
        return Err(StreamResult::FormatError);
    }

    // Verify CRC32 (covers bytes 4-11)
    let stored_crc = u32::from_le_bytes([input[0], input[1], input[2], input[3]]);
    let calculated_crc = crc32(&input[4..12], 0);

    if stored_crc != calculated_crc {
        return Err(StreamResult::DataError);
    }

    // Read backward size (little-endian)
    let backward_size_encoded =
        u32::from_le_bytes([input[4], input[5], input[6], input[7]]);

    // Convert back to actual size: size = (encoded + 1) * 4
    let backward_size = (backward_size_encoded as u64 + 1) * 4;

    // Validate backward size
    if backward_size < BACKWARD_SIZE_MIN || backward_size > BACKWARD_SIZE_MAX {
        return Err(StreamResult::ProgError);
    }

    // Check reserved byte (must be 0)
    if input[8] != 0x00 {
        return Err(StreamResult::OptionsError);
    }

    // Extract check type
    let check_byte = input[9];

    // Check that upper 4 bits are zero
    if (check_byte & 0xF0) != 0 {
        return Err(StreamResult::OptionsError);
    }

    let check = match check_byte & 0x0F {
        0 => CheckType::None,
        1 => CheckType::Crc32,
        2 => CheckType::Crc64,
        3 => CheckType::Sha256,
        _ => return Err(StreamResult::OptionsError),
    };

    Ok(StreamFlags {
        version: 0,
        check,
        backward_size,
    })
}

/// Compare two stream flags structures
///
/// # Arguments
/// * `a` - First stream flags
/// * `b` - Second stream flags
///
/// # Returns
/// * `StreamResult::Ok` - Flags are equal
/// * `StreamResult::OptionsError` - Version mismatch or invalid versions
/// * `StreamResult::ProgError` - Invalid check type or backward size
/// * `StreamResult::DataError` - Check type or backward size mismatch
pub fn stream_flags_compare(a: &StreamFlags, b: &StreamFlags) -> StreamResult {
    // Check versions - must both be 0
    if !a.is_valid_version() || !b.is_valid_version() {
        return StreamResult::OptionsError;
    }

    // Version mismatch
    if a.version != b.version {
        return StreamResult::OptionsError;
    }

    // Validate check types
    if !a.is_valid_check() || !b.is_valid_check() {
        return StreamResult::ProgError;
    }

    // Check types must match
    if a.check != b.check {
        return StreamResult::DataError;
    }

    // Skip backward size comparison if either is unknown (u64::MAX represents LZMA_VLI_UNKNOWN)
    let a_unknown = a.backward_size == u64::MAX || a.backward_size > BACKWARD_SIZE_MAX + 4;
    let b_unknown = b.backward_size == u64::MAX || b.backward_size > BACKWARD_SIZE_MAX + 4;

    if a_unknown || b_unknown {
        return StreamResult::Ok;
    }

    // Validate backward sizes
    if !a.is_valid_backward_size() || !b.is_valid_backward_size() {
        return StreamResult::ProgError;
    }

    // Backward sizes must match
    if a.backward_size != b.backward_size {
        return StreamResult::DataError;
    }

    StreamResult::Ok
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stream_header_encode() {
        let mut buffer = [0u8; STREAM_HEADER_SIZE];

        for check in [CheckType::None, CheckType::Crc32, CheckType::Crc64, CheckType::Sha256] {
            let flags = StreamFlags::new(check);
            let result = stream_header_encode(&flags, &mut buffer);
            assert_eq!(result, StreamResult::Ok);

            // Check magic bytes
            assert_eq!(&buffer[0..6], &HEADER_MAGIC);

            // Check stream flags
            assert_eq!(buffer[6], 0x00);
            assert_eq!(buffer[7], check as u8);

            // Verify CRC32
            let stored_crc = u32::from_le_bytes([buffer[8], buffer[9], buffer[10], buffer[11]]);
            let calculated_crc = crc32(&buffer[6..8], 0);
            assert_eq!(stored_crc, calculated_crc);
        }
    }

    #[test]
    fn test_stream_header_encode_invalid_version() {
        let mut buffer = [0u8; STREAM_HEADER_SIZE];
        let flags = StreamFlags {
            version: 1,
            check: CheckType::Crc32,
            backward_size: BACKWARD_SIZE_MIN,
        };
        let result = stream_header_encode(&flags, &mut buffer);
        assert_eq!(result, StreamResult::OptionsError);
    }

    #[test]
    fn test_stream_header_decode() {
        let mut buffer = [0u8; STREAM_HEADER_SIZE];
        let flags = StreamFlags::new(CheckType::Crc32);
        stream_header_encode(&flags, &mut buffer).unwrap();

        let decoded = stream_header_decode(&buffer).unwrap();
        assert_eq!(decoded.version, 0);
        assert_eq!(decoded.check, CheckType::Crc32);
        assert_eq!(decoded.backward_size, u64::MAX); // Unknown for header
    }

    #[test]
    fn test_stream_header_decode_invalid_magic() {
        let mut buffer = [0u8; STREAM_HEADER_SIZE];
        let flags = StreamFlags::new(CheckType::Crc32);
        stream_header_encode(&flags, &mut buffer).unwrap();

        // Corrupt magic byte
        buffer[0] ^= 1;
        let result = stream_header_decode(&buffer);
        assert_eq!(result, Err(StreamResult::FormatError));
    }

    #[test]
    fn test_stream_header_decode_invalid_reserved() {
        let mut buffer = [0u8; STREAM_HEADER_SIZE];
        let flags = StreamFlags::new(CheckType::Crc32);
        stream_header_encode(&flags, &mut buffer).unwrap();

        // Set reserved byte
        buffer[6] = 0x01;
        // Recalculate CRC
        let crc = crc32(&buffer[6..8], 0);
        buffer[8..12].copy_from_slice(&crc.to_le_bytes());

        let result = stream_header_decode(&buffer);
        assert_eq!(result, Err(StreamResult::OptionsError));
    }

    #[test]
    fn test_stream_header_decode_invalid_check() {
        let mut buffer = [0u8; STREAM_HEADER_SIZE];
        let flags = StreamFlags::new(CheckType::Crc32);
        stream_header_encode(&flags, &mut buffer).unwrap();

        // Set invalid check (upper bits set)
        buffer[7] = 0xF2;
        // Recalculate CRC
        let crc = crc32(&buffer[6..8], 0);
        buffer[8..12].copy_from_slice(&crc.to_le_bytes());

        let result = stream_header_decode(&buffer);
        assert_eq!(result, Err(StreamResult::OptionsError));
    }

    #[test]
    fn test_stream_header_decode_crc_mismatch() {
        let mut buffer = [0u8; STREAM_HEADER_SIZE];
        let flags = StreamFlags::new(CheckType::Crc32);
        stream_header_encode(&flags, &mut buffer).unwrap();

        // Corrupt CRC byte (not the stream flags, to test CRC mismatch specifically)
        buffer[10] ^= 1;

        let result = stream_header_decode(&buffer);
        assert_eq!(result, Err(StreamResult::DataError));
    }

    #[test]
    fn test_stream_footer_encode() {
        let mut buffer = [0u8; STREAM_HEADER_SIZE];

        for check in [CheckType::None, CheckType::Crc32, CheckType::Crc64, CheckType::Sha256] {
            let flags = StreamFlags {
                version: 0,
                check,
                backward_size: BACKWARD_SIZE_MIN,
            };
            let result = stream_footer_encode(&flags, &mut buffer);
            assert_eq!(result, StreamResult::Ok);

            // Verify CRC32
            let stored_crc = u32::from_le_bytes([buffer[0], buffer[1], buffer[2], buffer[3]]);
            let calculated_crc = crc32(&buffer[4..12], 0);
            assert_eq!(stored_crc, calculated_crc);

            // Check backward size encoding
            let backward_encoded = u32::from_le_bytes([buffer[4], buffer[5], buffer[6], buffer[7]]);
            assert_eq!(backward_encoded, (BACKWARD_SIZE_MIN / 4 - 1) as u32);

            // Check stream flags
            assert_eq!(buffer[8], 0x00);
            assert_eq!(buffer[9], check as u8);

            // Check footer magic
            assert_eq!(&buffer[10..12], &FOOTER_MAGIC);
        }
    }

    #[test]
    fn test_stream_footer_encode_invalid_version() {
        let mut buffer = [0u8; STREAM_HEADER_SIZE];
        let flags = StreamFlags {
            version: 1,
            check: CheckType::Crc32,
            backward_size: BACKWARD_SIZE_MIN,
        };
        let result = stream_footer_encode(&flags, &mut buffer);
        assert_eq!(result, StreamResult::OptionsError);
    }

    #[test]
    fn test_stream_footer_encode_invalid_backward_size() {
        let mut buffer = [0u8; STREAM_HEADER_SIZE];

        // Too small
        let flags = StreamFlags {
            version: 0,
            check: CheckType::Crc32,
            backward_size: BACKWARD_SIZE_MIN - 1,
        };
        let result = stream_footer_encode(&flags, &mut buffer);
        assert_eq!(result, StreamResult::ProgError);

        // Too large
        let flags = StreamFlags {
            version: 0,
            check: CheckType::Crc32,
            backward_size: BACKWARD_SIZE_MAX + 4,
        };
        let result = stream_footer_encode(&flags, &mut buffer);
        assert_eq!(result, StreamResult::ProgError);

        // Not aligned to 4
        let flags = StreamFlags {
            version: 0,
            check: CheckType::Crc32,
            backward_size: BACKWARD_SIZE_MIN + 1,
        };
        let result = stream_footer_encode(&flags, &mut buffer);
        assert_eq!(result, StreamResult::ProgError);
    }

    #[test]
    fn test_stream_footer_decode() {
        let mut buffer = [0u8; STREAM_HEADER_SIZE];
        let flags = StreamFlags {
            version: 0,
            check: CheckType::Crc32,
            backward_size: BACKWARD_SIZE_MIN,
        };
        stream_footer_encode(&flags, &mut buffer).unwrap();

        let decoded = stream_footer_decode(&buffer).unwrap();
        assert_eq!(decoded.version, 0);
        assert_eq!(decoded.check, CheckType::Crc32);
        assert_eq!(decoded.backward_size, BACKWARD_SIZE_MIN);
    }

    #[test]
    fn test_stream_footer_decode_invalid_magic() {
        let mut buffer = [0u8; STREAM_HEADER_SIZE];
        let flags = StreamFlags {
            version: 0,
            check: CheckType::Crc32,
            backward_size: BACKWARD_SIZE_MIN,
        };
        stream_footer_encode(&flags, &mut buffer).unwrap();

        // Corrupt magic byte
        buffer[11] ^= 1;
        let result = stream_footer_decode(&buffer);
        assert_eq!(result, Err(StreamResult::FormatError));
    }

    #[test]
    fn test_stream_footer_decode_crc_mismatch() {
        let mut buffer = [0u8; STREAM_HEADER_SIZE];
        let flags = StreamFlags {
            version: 0,
            check: CheckType::Crc32,
            backward_size: BACKWARD_SIZE_MIN,
        };
        stream_footer_encode(&flags, &mut buffer).unwrap();

        // Corrupt CRC
        buffer[0] ^= 1;
        let result = stream_footer_decode(&buffer);
        assert_eq!(result, Err(StreamResult::DataError));
    }

    #[test]
    fn test_stream_flags_compare_equal() {
        let a = StreamFlags {
            version: 0,
            check: CheckType::Crc32,
            backward_size: BACKWARD_SIZE_MIN,
        };
        let b = StreamFlags {
            version: 0,
            check: CheckType::Crc32,
            backward_size: BACKWARD_SIZE_MIN,
        };
        assert_eq!(stream_flags_compare(&a, &b), StreamResult::Ok);
    }

    #[test]
    fn test_stream_flags_compare_version_mismatch() {
        let a = StreamFlags {
            version: 1,
            check: CheckType::Crc32,
            backward_size: BACKWARD_SIZE_MIN,
        };
        let b = StreamFlags {
            version: 0,
            check: CheckType::Crc32,
            backward_size: BACKWARD_SIZE_MIN,
        };
        assert_eq!(stream_flags_compare(&a, &b), StreamResult::OptionsError);
    }

    #[test]
    fn test_stream_flags_compare_check_mismatch() {
        let a = StreamFlags {
            version: 0,
            check: CheckType::Crc32,
            backward_size: BACKWARD_SIZE_MIN,
        };
        let b = StreamFlags {
            version: 0,
            check: CheckType::Crc64,
            backward_size: BACKWARD_SIZE_MIN,
        };
        assert_eq!(stream_flags_compare(&a, &b), StreamResult::DataError);
    }

    #[test]
    fn test_stream_flags_compare_backward_size_unknown() {
        // When either backward_size is unknown, comparison is skipped
        let a = StreamFlags {
            version: 0,
            check: CheckType::Crc32,
            backward_size: u64::MAX, // Unknown
        };
        let b = StreamFlags {
            version: 0,
            check: CheckType::Crc32,
            backward_size: BACKWARD_SIZE_MIN,
        };
        assert_eq!(stream_flags_compare(&a, &b), StreamResult::Ok);
    }

    #[test]
    fn test_stream_flags_compare_backward_size_mismatch() {
        let a = StreamFlags {
            version: 0,
            check: CheckType::Crc32,
            backward_size: BACKWARD_SIZE_MIN,
        };
        let b = StreamFlags {
            version: 0,
            check: CheckType::Crc32,
            backward_size: BACKWARD_SIZE_MIN + 4,
        };
        assert_eq!(stream_flags_compare(&a, &b), StreamResult::DataError);
    }

    #[test]
    fn test_stream_flags_compare_invalid_backward_size() {
        let a = StreamFlags {
            version: 0,
            check: CheckType::Crc32,
            backward_size: BACKWARD_SIZE_MAX + 4, // Invalid
        };
        let b = StreamFlags {
            version: 0,
            check: CheckType::Crc32,
            backward_size: BACKWARD_SIZE_MIN,
        };
        assert_eq!(stream_flags_compare(&a, &b), StreamResult::ProgError);
    }
}
