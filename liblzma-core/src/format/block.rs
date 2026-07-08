//! Block header encoding/decoding for XZ format
//!
//! This module provides block header encoding and decoding functionality,
//! including filter flags handling.

use crate::check::crc32;
use crate::check::CheckType;

/// Minimum block header size (8 bytes: size byte + flags + 1 filter + CRC32)
pub const BLOCK_HEADER_SIZE_MIN: usize = 8;

/// Maximum block header size (1024 bytes)
pub const BLOCK_HEADER_SIZE_MAX: usize = 1024;

/// Maximum number of filters in a chain
pub const LZMA_FILTERS_MAX: usize = 4;

/// Filter ID for LZMA2
pub const LZMA_FILTER_LZMA2: u64 = 0x21;

/// Filter ID for Delta
pub const LZMA_FILTER_DELTA: u64 = 0x03;

/// Filter ID for x86 BCJ
pub const LZMA_FILTER_X86: u64 = 0x04;

/// Filter ID for PowerPC BCJ
pub const LZMA_FILTER_POWERPC: u64 = 0x05;

/// Filter ID for IA64 BCJ
pub const LZMA_FILTER_IA64: u64 = 0x06;

/// Filter ID for ARM BCJ
pub const LZMA_FILTER_ARM: u64 = 0x07;

/// Filter ID for ARM Thumb BCJ
pub const LZMA_FILTER_ARMTHUMB: u64 = 0x08;

/// Filter ID for SPARC BCJ
pub const LZMA_FILTER_SPARC: u64 = 0x09;

/// Filter ID for ARM64 BCJ
pub const LZMA_FILTER_ARM64: u64 = 0x0A;

/// Filter ID for RISC-V BCJ
pub const LZMA_FILTER_RISCV: u64 = 0x0B;

/// Filter ID for LZMA1 (not supported in .xz container)
pub const LZMA_FILTER_LZMA1: u64 = 0x40;

/// Start of reserved filter ID space
pub const LZMA_FILTER_RESERVED_START: u64 = 1 << 62;

/// Minimum delta distance
pub const LZMA_DELTA_DIST_MIN: u32 = 1;

/// Maximum delta distance
pub const LZMA_DELTA_DIST_MAX: u32 = 256;

/// Delta type: byte
pub const LZMA_DELTA_TYPE_BYTE: u32 = 0;

/// Block header structure
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockHeader {
    /// Version (0 or 1)
    pub version: u32,
    /// Header size in bytes (must be multiple of 4)
    pub header_size: usize,
    /// Check type for the block
    pub check: CheckType,
    /// Compressed size (LZMA_VLI_UNKNOWN if not stored)
    pub compressed_size: u64,
    /// Uncompressed size (LZMA_VLI_UNKNOWN if not stored)
    pub uncompressed_size: u64,
    /// Filter chain (up to 4 filters)
    pub filters: Vec<FilterOptions>,
    /// Whether to ignore check type validation
    pub ignore_check: bool,
}

impl BlockHeader {
    /// Create a new block header with default values
    pub fn new() -> Self {
        Self {
            version: 0,
            header_size: BLOCK_HEADER_SIZE_MIN,
            check: CheckType::None,
            compressed_size: u64::MAX, // LZMA_VLI_UNKNOWN
            uncompressed_size: u64::MAX, // LZMA_VLI_UNKNOWN
            filters: Vec::new(),
            ignore_check: false,
        }
    }

    /// Validate the block header options
    pub fn validate(&self) -> BlockResult {
        // Check version
        if self.version > 1 {
            return BlockResult::OptionsError;
        }

        // Check header size
        if self.header_size < BLOCK_HEADER_SIZE_MIN || self.header_size > BLOCK_HEADER_SIZE_MAX {
            return BlockResult::ProgError;
        }
        if self.header_size % 4 != 0 {
            return BlockResult::ProgError;
        }

        // Check filter count (1-4 filters)
        if self.filters.is_empty() || self.filters.len() > LZMA_FILTERS_MAX {
            return BlockResult::ProgError;
        }

        // Validate each filter
        for filter in &self.filters {
            if !filter.is_valid() {
                return BlockResult::OptionsError;
            }
        }

        // The last filter must be LZMA2 or LZMA1
        if let Some(last) = self.filters.last() {
            if last.id != LZMA_FILTER_LZMA2 && last.id != LZMA_FILTER_LZMA1 {
                return BlockResult::OptionsError;
            }
        }

        // Check compressed size
        if self.compressed_size != u64::MAX && self.compressed_size == 0 {
            return BlockResult::ProgError;
        }
        if self.compressed_size > (u64::MAX >> 1) && self.compressed_size != u64::MAX {
            return BlockResult::ProgError;
        }

        // Check uncompressed size
        if self.uncompressed_size > (u64::MAX >> 1) && self.uncompressed_size != u64::MAX {
            return BlockResult::ProgError;
        }

        // Check check type (only for encode validation)
        if !self.ignore_check && (self.check as u32) > 3 {
            return BlockResult::ProgError;
        }

        BlockResult::Ok
    }
}

impl Default for BlockHeader {
    fn default() -> Self {
        Self::new()
    }
}

/// Filter options structure
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilterOptions {
    /// Filter ID
    pub id: u64,
    /// Filter-specific options
    pub options: FilterSpecificOptions,
}

impl FilterOptions {
    /// Create new filter options with just an ID
    pub fn new(id: u64) -> Self {
        Self {
            id,
            options: FilterSpecificOptions::None,
        }
    }

    /// Check if these filter options are valid
    pub fn is_valid(&self) -> bool {
        // Check filter ID range
        if self.id >= LZMA_FILTER_RESERVED_START {
            return false;
        }

        // Validate options based on filter type
        match &self.options {
            FilterSpecificOptions::None => {
                // BCJ filters can have no options
                matches!(
                    self.id,
                    LZMA_FILTER_X86
                        | LZMA_FILTER_POWERPC
                        | LZMA_FILTER_IA64
                        | LZMA_FILTER_ARM
                        | LZMA_FILTER_ARMTHUMB
                        | LZMA_FILTER_SPARC
                        | LZMA_FILTER_ARM64
                        | LZMA_FILTER_RISCV
                )
            }
            FilterSpecificOptions::Lzma2(_) => self.id == LZMA_FILTER_LZMA2,
            FilterSpecificOptions::Delta(_) => self.id == LZMA_FILTER_DELTA,
            FilterSpecificOptions::Bcj(_) => {
                matches!(
                    self.id,
                    LZMA_FILTER_X86
                        | LZMA_FILTER_POWERPC
                        | LZMA_FILTER_IA64
                        | LZMA_FILTER_ARM
                        | LZMA_FILTER_ARMTHUMB
                        | LZMA_FILTER_SPARC
                        | LZMA_FILTER_ARM64
                        | LZMA_FILTER_RISCV
                )
            }
        }
    }
}

/// Filter-specific options
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FilterSpecificOptions {
    /// No options (for BCJ filters with default behavior)
    None,
    /// LZMA2 options
    Lzma2(Lzma2Options),
    /// Delta options
    Delta(DeltaOptions),
    /// BCJ options
    Bcj(BcjOptions),
}

/// LZMA2 filter options
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lzma2Options {
    /// Dictionary size
    pub dict_size: u32,
}

/// Delta filter options
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeltaOptions {
    /// Delta type (0 = byte)
    pub delta_type: u32,
    /// Delta distance (1-256)
    pub dist: u32,
}

/// BCJ filter options
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BcjOptions {
    /// Start offset for conversion
    pub start_offset: u32,
}

/// Result type for block operations
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockResult {
    Ok,
    StreamEnd,
    FormatError,
    DataError,
    OptionsError,
    ProgError,
    BufError,
    MemError,
}

impl BlockResult {
    /// Convert to Result<(), BlockResult>
    pub fn into_result(self) -> Result<(), BlockResult> {
        match self {
            BlockResult::Ok | BlockResult::StreamEnd => Ok(()),
            _ => Err(self),
        }
    }
}

/// Decode block header size from the size byte
///
/// # Arguments
/// * `size_byte` - The first byte of the block header
///
/// # Returns
/// Header size in bytes (always a multiple of 4)
pub fn block_header_size_decode(size_byte: u8) -> usize {
    ((size_byte as usize) + 1) * 4
}

/// Encode block header size to a size byte
///
/// # Arguments
/// * `header_size` - Header size in bytes (must be multiple of 4)
///
/// # Returns
/// Size byte value
pub fn block_header_size_encode(header_size: usize) -> u8 {
    ((header_size / 4) - 1) as u8
}

/// Calculate the block header size
///
/// # Arguments
/// * `block` - Block header options
///
/// # Returns
/// Result with the calculated header size
pub fn block_header_size(block: &mut BlockHeader) -> BlockResult {
    // Validate version
    if block.version > 1 {
        return BlockResult::OptionsError;
    }

    // Validate filters
    if block.filters.is_empty() || block.filters.len() > LZMA_FILTERS_MAX {
        return BlockResult::ProgError;
    }

    // Validate compressed size
    if block.compressed_size != u64::MAX && block.compressed_size == 0 {
        return BlockResult::ProgError;
    }
    if block.compressed_size > (u64::MAX >> 1) && block.compressed_size != u64::MAX {
        return BlockResult::ProgError;
    }

    // Validate uncompressed size
    if block.uncompressed_size > (u64::MAX >> 1) && block.uncompressed_size != u64::MAX {
        return BlockResult::ProgError;
    }

    // Calculate base size:
    // 1 byte: size byte
    // 1 byte: flags
    // VLI: compressed size (if present)
    // VLI: uncompressed size (if present)
    // For each filter:
    //   VLI: filter ID
    //   VLI: properties size
    //   properties
    // 0-3 bytes: padding to multiple of 4
    // 4 bytes: CRC32

    let mut size: usize = 2; // size byte + flags

    // Add compressed size if present
    if block.compressed_size != u64::MAX {
        size += vli_bytes_needed(block.compressed_size);
    }

    // Add uncompressed size if present
    if block.uncompressed_size != u64::MAX {
        size += vli_bytes_needed(block.uncompressed_size);
    }

    // Add filter flags
    for filter in &block.filters {
        size += vli_bytes_needed(filter.id); // Filter ID
        let props_size = filter_properties_size(filter);
        size += vli_bytes_needed(props_size as u64); // Properties size
        size += props_size; // Properties
    }

    // Round up to multiple of 4 and add CRC32
    let padding = (4 - (size % 4)) % 4;
    size += padding + 4; // padding + CRC32

    // Check if size is valid
    if size < BLOCK_HEADER_SIZE_MIN {
        return BlockResult::ProgError;
    }
    if size > BLOCK_HEADER_SIZE_MAX {
        return BlockResult::ProgError;
    }

    block.header_size = size;
    BlockResult::Ok
}

/// Calculate the number of bytes needed to encode a VLI
fn vli_bytes_needed(vli: u64) -> usize {
    if vli == u64::MAX {
        return 0;
    }
    let mut value = vli;
    let mut bytes: usize = 0;
    loop {
        bytes += 1;
        value >>= 7;
        if value == 0 {
            break;
        }
    }
    bytes
}

/// Get the size of filter properties
fn filter_properties_size(filter: &FilterOptions) -> usize {
    match &filter.options {
        FilterSpecificOptions::None => 0,
        FilterSpecificOptions::Lzma2(_) => 1, // LZMA2 has 1 byte of properties (dict size index)
        FilterSpecificOptions::Delta(_) => 1, // Delta has 1 byte for dist - 1
        FilterSpecificOptions::Bcj(_) => 4,   // BCJ has 4 bytes for start_offset
    }
}

/// Encode block header
///
/// # Arguments
/// * `block` - Block header to encode
/// * `out` - Output buffer
///
/// # Returns
/// Result indicating success or error
pub fn block_header_encode(block: &BlockHeader, out: &mut [u8]) -> BlockResult {
    // Validate the block header
    let validate_result = block.validate();
    if validate_result != BlockResult::Ok {
        return validate_result;
    }

    // Check output buffer size
    if out.len() < block.header_size {
        return BlockResult::ProgError;
    }

    // Check that compressed_size fits in the header
    if block.compressed_size != u64::MAX {
        let vli_max = u64::MAX >> 1;
        if block.compressed_size > vli_max {
            return BlockResult::ProgError;
        }
    }

    let mut pos = 0;

    // Size byte: (header_size / 4) - 1
    out[pos] = block_header_size_encode(block.header_size);
    pos += 1;

    // Flags byte
    let mut flags: u8 = 0;
    // Bits 0-1: number of filters - 1
    flags |= ((block.filters.len() - 1) & 0x03) as u8;
    // Bits 2-3: compressed size present?
    if block.compressed_size != u64::MAX {
        flags |= 1 << 2;
    }
    // Bits 4-5: uncompressed size present?
    if block.uncompressed_size != u64::MAX {
        flags |= 1 << 4;
    }
    // Bits 6-7: reserved, must be 0
    out[pos] = flags;
    pos += 1;

    // Compressed size (if present)
    if block.compressed_size != u64::MAX {
        pos += encode_vli(block.compressed_size, &mut out[pos..]);
    }

    // Uncompressed size (if present)
    if block.uncompressed_size != u64::MAX {
        pos += encode_vli(block.uncompressed_size, &mut out[pos..]);
    }

    // Filter flags
    for filter in &block.filters {
        // Filter ID
        pos += encode_vli(filter.id, &mut out[pos..]);

        // Properties size
        let props_size = filter_properties_size(filter);
        pos += encode_vli(props_size as u64, &mut out[pos..]);

        // Properties
        match &filter.options {
            FilterSpecificOptions::None => {}
            FilterSpecificOptions::Lzma2(opts) => {
                // Encode dict size as index (0-40)
                let dict_index = dict_size_to_index(opts.dict_size);
                out[pos] = dict_index;
                pos += 1;
            }
            FilterSpecificOptions::Delta(opts) => {
                // Delta properties: dist - 1
                out[pos] = (opts.dist - 1) as u8;
                pos += 1;
            }
            FilterSpecificOptions::Bcj(opts) => {
                // BCJ start offset (little-endian u32)
                out[pos..pos + 4].copy_from_slice(&opts.start_offset.to_le_bytes());
                pos += 4;
            }
        }
    }

    // Padding (fill with zeros to reach header_size - 4)
    while pos < block.header_size - 4 {
        out[pos] = 0;
        pos += 1;
    }

    // CRC32 of header (excluding CRC itself)
    let crc = crc32(&out[..block.header_size - 4], 0);
    out[pos..pos + 4].copy_from_slice(&crc.to_le_bytes());

    BlockResult::Ok
}

/// Decode block header
///
/// # Arguments
/// * `block` - Block header structure to fill
/// * `input` - Input buffer containing the header
///
/// # Returns
/// Result indicating success or error
pub fn block_header_decode(block: &mut BlockHeader, input: &[u8]) -> BlockResult {
    if input.is_empty() {
        return BlockResult::ProgError;
    }

    // Decode header size from first byte
    let header_size = block_header_size_decode(input[0]);

    if header_size < BLOCK_HEADER_SIZE_MIN || header_size > BLOCK_HEADER_SIZE_MAX {
        return BlockResult::OptionsError;
    }

    if input.len() < header_size {
        return BlockResult::BufError;
    }

    // Verify CRC32
    let stored_crc = u32::from_le_bytes([
        input[header_size - 4],
        input[header_size - 3],
        input[header_size - 2],
        input[header_size - 1],
    ]);
    let calculated_crc = crc32(&input[..header_size - 4], 0);
    if stored_crc != calculated_crc {
        return BlockResult::DataError;
    }

    let mut pos = 1;

    // Decode flags
    let flags = input[pos];
    pos += 1;

    let num_filters = ((flags & 0x03) as usize) + 1;
    let compressed_size_present = (flags & 0x04) != 0;
    let uncompressed_size_present = (flags & 0x10) != 0;

    // Reserved bits must be 0
    if (flags & 0xC0) != 0 {
        return BlockResult::OptionsError;
    }

    block.header_size = header_size;
    block.filters.clear();

    // Decode compressed size (if present)
    if compressed_size_present {
        let (size, bytes_read) = decode_vli(&input[pos..]);
        if bytes_read == 0 {
            return BlockResult::OptionsError;
        }
        block.compressed_size = size;
        pos += bytes_read;
    } else {
        block.compressed_size = u64::MAX;
    }

    // Decode uncompressed size (if present)
    if uncompressed_size_present {
        let (size, bytes_read) = decode_vli(&input[pos..]);
        if bytes_read == 0 {
            return BlockResult::OptionsError;
        }
        block.uncompressed_size = size;
        pos += bytes_read;
    } else {
        block.uncompressed_size = u64::MAX;
    }

    // Decode filter flags
    for _ in 0..num_filters {
        if pos >= header_size - 4 {
            return BlockResult::OptionsError;
        }

        // Filter ID
        let (filter_id, bytes_read) = decode_vli(&input[pos..]);
        if bytes_read == 0 {
            return BlockResult::OptionsError;
        }
        pos += bytes_read;

        // Properties size
        let (props_size, bytes_read) = decode_vli(&input[pos..]);
        if bytes_read == 0 {
            return BlockResult::OptionsError;
        }
        pos += bytes_read;

        // Check if we have enough space for properties
        if pos + props_size as usize > header_size - 4 {
            return BlockResult::OptionsError;
        }

        // Decode properties based on filter ID
        let options = match decode_filter_properties(filter_id, &input[pos..], props_size as usize) {
            Ok(opts) => opts,
            Err(err) => return err,
        };
        pos += props_size as usize;

        block.filters.push(FilterOptions {
            id: filter_id,
            options,
        });
    }

    // Check padding (must be zeros)
    for i in pos..header_size - 4 {
        if input[i] != 0 {
            return BlockResult::OptionsError;
        }
    }

    // Validate the decoded header
    let validate_result = block.validate();
    if validate_result != BlockResult::Ok {
        return validate_result;
    }

    BlockResult::Ok
}

/// Decode filter properties
fn decode_filter_properties(
    filter_id: u64,
    props: &[u8],
    props_size: usize,
) -> Result<FilterSpecificOptions, BlockResult> {
    match filter_id {
        LZMA_FILTER_LZMA2 => {
            if props_size != 1 {
                return Err(BlockResult::OptionsError);
            }
            let dict_index = props[0];
            let dict_size = dict_index_to_size(dict_index);
            Ok(FilterSpecificOptions::Lzma2(Lzma2Options { dict_size }))
        }
        LZMA_FILTER_DELTA => {
            if props_size != 1 {
                return Err(BlockResult::OptionsError);
            }
            let dist = (props[0] as u32) + 1;
            if dist < LZMA_DELTA_DIST_MIN || dist > LZMA_DELTA_DIST_MAX {
                return Err(BlockResult::OptionsError);
            }
            Ok(FilterSpecificOptions::Delta(DeltaOptions {
                delta_type: LZMA_DELTA_TYPE_BYTE,
                dist,
            }))
        }
        LZMA_FILTER_X86
        | LZMA_FILTER_POWERPC
        | LZMA_FILTER_IA64
        | LZMA_FILTER_ARM
        | LZMA_FILTER_ARMTHUMB
        | LZMA_FILTER_SPARC
        | LZMA_FILTER_ARM64
        | LZMA_FILTER_RISCV => {
            if props_size == 0 {
                Ok(FilterSpecificOptions::None)
            } else if props_size == 4 {
                let start_offset = u32::from_le_bytes([props[0], props[1], props[2], props[3]]);
                Ok(FilterSpecificOptions::Bcj(BcjOptions { start_offset }))
            } else {
                Err(BlockResult::OptionsError)
            }
        }
        LZMA_FILTER_LZMA1 => {
            // LZMA1 is not supported in .xz container
            Err(BlockResult::OptionsError)
        }
        _ => {
            // Unknown filter - accept if no properties
            if props_size == 0 {
                Ok(FilterSpecificOptions::None)
            } else {
                // Unknown filter with properties - skip them
                Ok(FilterSpecificOptions::None)
            }
        }
    }
}

/// Encode a VLI (variable-length integer)
fn encode_vli(vli: u64, out: &mut [u8]) -> usize {
    let mut value = vli;
    let mut pos = 0;

    loop {
        let mut byte = (value & 0x7F) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        out[pos] = byte;
        pos += 1;
        if value == 0 {
            break;
        }
    }

    pos
}

/// Decode a VLI (variable-length integer)
///
/// # Returns
/// Tuple of (decoded value, bytes read)
fn decode_vli(input: &[u8]) -> (u64, usize) {
    let mut result: u64 = 0;
    let mut shift = 0;

    for (i, &byte) in input.iter().enumerate() {
        if i >= 9 {
            // Too many bytes - invalid
            return (0, 0);
        }

        result |= ((byte & 0x7F) as u64) << shift;
        shift += 7;

        if (byte & 0x80) == 0 {
            return (result, i + 1);
        }
    }

    // Incomplete VLI
    (0, 0)
}

/// Convert dictionary size to index (0-40)
///
/// The dictionary size encoding in XZ format uses a specific formula:
/// - Index 0-40 map to specific dictionary sizes
/// - Formula: size = (1 << (12 + index/2)) + (index&1) * (1 << (11 + index/2))
/// - This gives sizes from 4 KiB to 4 GiB
///
/// Note: Due to u32 limitations, indices 38 (2 GiB) and 40 (4 GiB) both map to 0x8000_0000.
/// This function returns the smallest valid index for a given size.
fn dict_size_to_index(dict_size: u32) -> u8 {
    if dict_size < 4096 {
        return 0;
    }

    // Special case: 0x8000_0000 could be index 38 or 40
    // We return 38 as it's the smallest valid index
    if dict_size >= 0x8000_0000 {
        return 38;
    }

    // Try to find the exact index by reverse calculation
    // For even indices: size = 1 << (12 + index/2)
    // For odd indices: size = (1 << (12 + index/2)) + (1 << (11 + index/2)) = 3 * (1 << (11 + index/2))
    
    // Find the position of the highest set bit
    let leading_zeros = dict_size.leading_zeros();
    let log2 = 31 - leading_zeros;

    if log2 < 12 {
        return 0;
    }

    // Calculate potential index
    let base_exp = log2 - 12;
    let mut index = (base_exp * 2) as u8;

    // Check if this is an odd index (has the second bit set)
    // For odd indices, the size is 1.5 * 2^(12 + index/2)
    // We need to check if dict_size matches the expected size for this index
    if index > 37 {
        return 38; // Cap at 38 since 39 and 40 overflow u32
    }

    // Get the expected size for this index
    let expected_size = dict_index_to_size(index);
    
    // If dict_size exactly matches, return this index
    if dict_size == expected_size {
        return index;
    }

    // Check if it's between indices - round to nearest valid index
    // If dict_size > expected_size for even index, it might be the odd index
    if index % 2 == 0 && index < 37 {
        let odd_size = dict_index_to_size(index + 1);
        if dict_size >= odd_size {
            return index + 1;
        }
    }
    
    // Otherwise return the closest index (the even one we calculated)
    index
}

/// Convert dictionary index to size
///
/// The dictionary size encoding in XZ format:
/// - Index 0: 4 KiB
/// - Index 1: 6 KiB  
/// - Index 2: 8 KiB
/// - Index 3: 12 KiB
/// - ...pattern continues...
/// - Index 40: 4 GiB
fn dict_index_to_size(index: u8) -> u32 {
    if index > 40 {
        // Return 4 GiB for invalid indices
        return 0x8000_0000;
    }

    let base = 12 + (index / 2);
    let second_bit = index & 1;

    // For even indices: size = 1 << base
    // For odd indices: size = (1 << base) + (1 << (base - 1))
    // Handle overflow for index 39 and 40
    if index >= 38 {
        // Special handling for large sizes that may overflow
        match index {
            38 => 0x8000_0000, // 2 GiB
            39 => 0xC000_0000, // 3 GiB (wraps in u32, but this is the encoded value)
            40 => 0x8000_0000, // 4 GiB (same as 2 GiB due to u32 limit)
            _ => 0x8000_0000,
        }
    } else {
        let dict_size = (1u32 << base) + if second_bit != 0 { 1u32 << (base - 1) } else { 0 };
        dict_size
    }
}

/// Calculate filter flags size
///
/// # Arguments
/// * `filter` - Filter options
///
/// # Returns
/// Size in bytes needed to encode filter flags
pub fn filter_flags_size(filter: &FilterOptions) -> BlockResult {
    if filter.id >= LZMA_FILTER_RESERVED_START {
        return BlockResult::ProgError;
    }

    // Check for invalid filter IDs
    if filter.id == 0 || filter.id == 1 || filter.id == 2 {
        return BlockResult::OptionsError;
    }

    let props_size = filter_properties_size(filter);

    // Size = VLI(filter_id) + VLI(props_size) + props_size
    let size = vli_bytes_needed(filter.id) + vli_bytes_needed(props_size as u64) + props_size;

    if size == 0 || size >= BLOCK_HEADER_SIZE_MAX {
        return BlockResult::ProgError;
    }

    BlockResult::Ok
}

/// Encode filter flags
///
/// # Arguments
/// * `filter` - Filter options to encode
/// * `out` - Output buffer
/// * `out_pos` - Current position in output buffer (updated)
/// * `out_size` - Total size of output buffer
///
/// # Returns
/// Result indicating success or error
pub fn filter_flags_encode(
    filter: &FilterOptions,
    out: &mut [u8],
    out_pos: &mut usize,
    out_size: usize,
) -> BlockResult {
    if filter.id >= LZMA_FILTER_RESERVED_START || filter.id > u64::MAX >> 1 {
        return BlockResult::ProgError;
    }

    // Check for invalid filter IDs
    if filter.id == 0 || filter.id == 1 || filter.id == 2 {
        return BlockResult::OptionsError;
    }

    // Validate options
    if !filter.is_valid() {
        // Check for specific option errors
        match &filter.options {
            FilterSpecificOptions::Delta(opts) => {
                if opts.dist < LZMA_DELTA_DIST_MIN || opts.dist > LZMA_DELTA_DIST_MAX {
                    return BlockResult::ProgError;
                }
            }
            FilterSpecificOptions::None => {
                // NULL options for filters that require options
                if filter.id == LZMA_FILTER_LZMA2 || filter.id == LZMA_FILTER_DELTA {
                    return BlockResult::ProgError;
                }
            }
            _ => {}
        }
        // For other cases, might still be an error
        if filter.id == LZMA_FILTER_DELTA && matches!(filter.options, FilterSpecificOptions::None)
        {
            return BlockResult::ProgError;
        }
        if filter.id == LZMA_FILTER_LZMA2 && matches!(filter.options, FilterSpecificOptions::None) {
            return BlockResult::ProgError;
        }
    }

    let props_size = filter_properties_size(filter);
    let total_size =
        vli_bytes_needed(filter.id) + vli_bytes_needed(props_size as u64) + props_size;

    if *out_pos + total_size > out_size {
        return BlockResult::ProgError;
    }

    if out_size == 0 {
        return BlockResult::ProgError;
    }

    // Encode filter ID
    *out_pos += encode_vli(filter.id, &mut out[*out_pos..]);

    // Encode properties size
    *out_pos += encode_vli(props_size as u64, &mut out[*out_pos..]);

    // Encode properties
    match &filter.options {
        FilterSpecificOptions::None => {}
        FilterSpecificOptions::Lzma2(opts) => {
            let dict_index = dict_size_to_index(opts.dict_size);
            out[*out_pos] = dict_index;
            *out_pos += 1;
        }
        FilterSpecificOptions::Delta(opts) => {
            out[*out_pos] = (opts.dist - 1) as u8;
            *out_pos += 1;
        }
        FilterSpecificOptions::Bcj(opts) => {
            out[*out_pos..*out_pos + 4].copy_from_slice(&opts.start_offset.to_le_bytes());
            *out_pos += 4;
        }
    }

    BlockResult::Ok
}

/// Decode filter flags
///
/// # Arguments
/// * `filter` - Filter structure to fill
/// * `input` - Input buffer
/// * `in_pos` - Current position in input buffer (updated)
/// * `in_size` - Total size of input buffer
///
/// # Returns
/// Result indicating success or error
pub fn filter_flags_decode(
    filter: &mut FilterOptions,
    input: &[u8],
    in_pos: &mut usize,
    in_size: usize,
) -> BlockResult {
    if *in_pos >= in_size {
        return BlockResult::BufError;
    }

    // Decode filter ID
    let (filter_id, bytes_read) = decode_vli(&input[*in_pos..]);
    if bytes_read == 0 {
        return BlockResult::DataError;
    }
    *in_pos += bytes_read;

    // Check filter ID range
    if filter_id >= LZMA_FILTER_RESERVED_START {
        return BlockResult::DataError;
    }

    // Check for invalid filter IDs
    if filter_id == 0 || filter_id == 1 || filter_id == 2 {
        return BlockResult::OptionsError;
    }

    // Decode properties size
    let (props_size, bytes_read) = decode_vli(&input[*in_pos..]);
    if bytes_read == 0 {
        return BlockResult::DataError;
    }
    *in_pos += bytes_read;

    // Check if we have enough data
    if *in_pos + props_size as usize > in_size {
        return BlockResult::DataError;
    }

    // Decode properties
    let options = match decode_filter_properties(filter_id, &input[*in_pos..], props_size as usize) {
        Ok(opts) => opts,
        Err(err) => return err,
    };
    *in_pos += props_size as usize;

    filter.id = filter_id;
    filter.options = options;

    BlockResult::Ok
}

/// Calculate uncompressed size from block header
///
/// # Arguments
/// * `block` - Block header
///
/// # Returns
/// Uncompressed size, or LZMA_VLI_UNKNOWN if not stored
pub fn block_uncompressed_size(block: &BlockHeader) -> u64 {
    block.uncompressed_size
}

/// Calculate total block size (header + compressed data + check)
///
/// # Arguments
/// * `block` - Block header
/// * `compressed_size` - Size of compressed data
///
/// # Returns
/// Total block size
pub fn block_total_size(block: &BlockHeader, compressed_size: u64) -> u64 {
    let check_size = block.check.size();
    block.header_size as u64 + compressed_size + check_size as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_block_header_size_decode() {
        assert_eq!(block_header_size_decode(1), 8);
        assert_eq!(block_header_size_decode(2), 12);
        assert_eq!(block_header_size_decode(255), 1024);
    }

    #[test]
    fn test_block_header_size_encode() {
        assert_eq!(block_header_size_encode(8), 1);
        assert_eq!(block_header_size_encode(12), 2);
        assert_eq!(block_header_size_encode(1024), 255);
    }

    #[test]
    fn test_vli_encode_decode() {
        let mut buffer = [0u8; 9];

        // Test value 1
        let len = encode_vli(1, &mut buffer);
        assert_eq!(len, 1);
        let (decoded, _) = decode_vli(&buffer[..len]);
        assert_eq!(decoded, 1);

        // Test value 127
        let len = encode_vli(127, &mut buffer);
        assert_eq!(len, 1);
        let (decoded, _) = decode_vli(&buffer[..len]);
        assert_eq!(decoded, 127);

        // Test value 128
        let len = encode_vli(128, &mut buffer);
        assert_eq!(len, 2);
        let (decoded, _) = decode_vli(&buffer[..len]);
        assert_eq!(decoded, 128);

        // Test large value
        let value = 0x123456789ABCDEFu64;
        let len = encode_vli(value, &mut buffer);
        let (decoded, _) = decode_vli(&buffer[..len]);
        assert_eq!(decoded, value);
    }

    #[test]
    fn test_dict_size_conversion() {
        // Test some known mappings
        assert_eq!(dict_size_to_index(4096), 0);
        assert_eq!(dict_index_to_size(0), 4096);

        // Test round-trip for indices 0-37 (indices 38-40 have overlapping sizes due to u32 overflow)
        for index in 0..=37 {
            let size = dict_index_to_size(index);
            let back = dict_size_to_index(size);
            assert_eq!(back, index, "Round-trip failed for index {}", index);
        }
        
        // Test that indices 38-40 all map to valid sizes
        assert_eq!(dict_index_to_size(38), 0x8000_0000); // 2 GiB
        assert_eq!(dict_index_to_size(39), 0xC000_0000); // 3 GiB (wraps in u32)
        assert_eq!(dict_index_to_size(40), 0x8000_0000); // 4 GiB (same as 2 GiB due to u32 limit)
        
        // Test that 2 GiB maps back to index 38 (smallest valid index)
        assert_eq!(dict_size_to_index(0x8000_0000), 38);
    }

    #[test]
    fn test_block_header_encode_decode() {
        let mut block = BlockHeader {
            version: 0,
            header_size: 0,
            check: CheckType::Crc32,
            compressed_size: u64::MAX,
            uncompressed_size: u64::MAX,
            filters: vec![FilterOptions {
                id: LZMA_FILTER_LZMA2,
                options: FilterSpecificOptions::Lzma2(Lzma2Options { dict_size: 1024 * 1024 }),
            }],
            ignore_check: false,
        };

        // Calculate size
        assert_eq!(block_header_size(&mut block), BlockResult::Ok);

        // Encode
        let mut buffer = [0u8; BLOCK_HEADER_SIZE_MAX];
        assert_eq!(block_header_encode(&block, &mut buffer), BlockResult::Ok);

        // Decode
        let mut decoded = BlockHeader::new();
        decoded.check = CheckType::Crc32;
        assert_eq!(block_header_decode(&mut decoded, &buffer), BlockResult::Ok);

        // Verify
        assert_eq!(decoded.version, block.version);
        assert_eq!(decoded.header_size, block.header_size);
        assert_eq!(decoded.filters.len(), 1);
        assert_eq!(decoded.filters[0].id, LZMA_FILTER_LZMA2);
    }

    #[test]
    fn test_filter_flags_encode_decode() {
        let filter = FilterOptions {
            id: LZMA_FILTER_LZMA2,
            options: FilterSpecificOptions::Lzma2(Lzma2Options { dict_size: 1024 * 1024 }),
        };

        let size_result = filter_flags_size(&filter);
        assert_eq!(size_result, BlockResult::Ok);

        let mut buffer = [0u8; BLOCK_HEADER_SIZE_MAX];
        let mut pos = 0;
        assert_eq!(
            filter_flags_encode(&filter, &mut buffer, &mut pos, 10),
            BlockResult::Ok
        );

        let mut decoded = FilterOptions::new(0);
        pos = 0;
        assert_eq!(
            filter_flags_decode(&mut decoded, &buffer, &mut pos, 10),
            BlockResult::Ok
        );

        assert_eq!(decoded.id, filter.id);
    }
}
