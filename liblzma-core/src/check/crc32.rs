//! CRC32 implementation using table-based approach
//!
//! This module provides CRC32 calculation using the standard IEEE 802.3 polynomial
//! (0xEDB88320 reversed, or 0x04C11DB7 normal).

/// CRC32 lookup table (256 entries)
static CRC32_TABLE: [u32; 256] = generate_crc32_table();

/// Generate the CRC32 lookup table at compile time
const fn generate_crc32_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let polynomial: u32 = 0xEDB88320;
    
    let mut i = 0;
    while i < 256 {
        let mut crc = i as u32;
        let mut j = 0;
        while j < 8 {
            let crc_low = crc & 1;
            crc >>= 1;
            if crc_low != 0 {
                crc ^= polynomial;
            }
            j += 1;
        }
        table[i] = crc;
        i += 1;
    }
    
    table
}

/// Calculate CRC32 checksum
///
/// # Arguments
/// * `data` - Input data buffer
/// * `init` - Initial CRC value (use 0 for fresh calculation, or previous CRC for continuation)
///
/// # Returns
/// CRC32 checksum value
///
/// Note: For fresh calculation, use init=0. For continuation, use the previous CRC result.
/// The function handles the standard CRC32 initial (0xFFFFFFFF) and final XOR internally.
#[inline]
pub fn crc32(data: &[u8], init: u32) -> u32 {
    // Standard CRC32: start with 0xFFFFFFFF for fresh calc, or use previous CRC directly
    let mut crc = if init == 0 { 0xFFFFFFFF } else { !init };
    
    for &byte in data {
        let index = ((crc ^ byte as u32) & 0xFF) as usize;
        crc = (crc >> 8) ^ CRC32_TABLE[index];
    }
    
    !crc
}

/// Calculate CRC32 checksum with slice-by-8 optimization for larger data
///
/// This function automatically switches to the optimized version for data >= 8 bytes.
#[inline]
pub fn crc32_optimized(data: &[u8], init: u32) -> u32 {
    if data.len() >= 8 {
        crc32_slice_by_8(data, init)
    } else {
        crc32(data, init)
    }
}

/// CRC32 calculation using slice-by-8 algorithm for better performance
/// Processes 8 bytes at a time using 8 lookup tables
fn crc32_slice_by_8(data: &[u8], init: u32) -> u32 {
    // Generate additional tables for slice-by-8
    let tables = generate_slice_by_8_tables();
    
    // For continuation, we need to un-XOR the init value
    let mut crc = if init == 0 { 0xFFFFFFFF } else { !init };
    let mut i = 0;
    
    // Process 8 bytes at a time
    while i + 8 <= data.len() {
        let chunk = &data[i..i + 8];
        crc = (tables[7][((crc ^ chunk[0] as u32) & 0xFF) as usize])
            ^ (tables[6][(((crc >> 8) ^ chunk[1] as u32) & 0xFF) as usize])
            ^ (tables[5][(((crc >> 16) ^ chunk[2] as u32) & 0xFF) as usize])
            ^ (tables[4][(((crc >> 24) ^ chunk[3] as u32) & 0xFF) as usize])
            ^ (tables[3][(chunk[4] as u32 & 0xFF) as usize])
            ^ (tables[2][(chunk[5] as u32 & 0xFF) as usize])
            ^ (tables[1][(chunk[6] as u32 & 0xFF) as usize])
            ^ (tables[0][(chunk[7] as u32 & 0xFF) as usize]);
        i += 8;
    }
    
    // Process remaining bytes
    while i < data.len() {
        let index = ((crc ^ data[i] as u32) & 0xFF) as usize;
        crc = (crc >> 8) ^ CRC32_TABLE[index];
        i += 1;
    }
    
    !crc
}

/// Generate 8 lookup tables for slice-by-8 algorithm
const fn generate_slice_by_8_tables() -> [[u32; 256]; 8] {
    let mut tables = [[0u32; 256]; 8];
    
    // First table is the standard CRC32 table
    tables[0] = CRC32_TABLE;
    
    // Generate remaining tables
    let mut i = 1;
    while i < 8 {
        let mut j = 0;
        while j < 256 {
            let mut crc = tables[i - 1][j];
            let mut k = 0;
            while k < 8 {
                let crc_low = crc & 1;
                crc >>= 1;
                if crc_low != 0 {
                    crc ^= 0xEDB88320;
                }
                k += 1;
            }
            tables[i][j] = crc;
            j += 1;
        }
        i += 1;
    }
    
    tables
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crc32_empty() {
        assert_eq!(crc32(&[], 0), 0);
    }

    #[test]
    fn test_crc32_simple() {
        // Test vector: "123456789" should produce 0xCBF43926
        let data = b"123456789";
        assert_eq!(crc32(data, 0), 0xCBF43926);
    }

    #[test]
    fn test_crc32_continuation() {
        // Test that we can continue CRC calculation
        let data1 = b"Hello";
        let data2 = b" World";
        
        let crc1 = crc32(data1, 0);
        let crc_combined = crc32(data2, crc1);
        let crc_full = crc32(b"Hello World", 0);
        
        assert_eq!(crc_combined, crc_full);
    }

    #[test]
    fn test_crc32_optimized_matches_basic() {
        let data = b"The quick brown fox jumps over the lazy dog";
        assert_eq!(crc32(data, 0), crc32_optimized(data, 0));
    }

    #[test]
    fn test_crc32_various_sizes() {
        let data: Vec<u8> = (0..256).map(|i| i as u8).collect();
        
        for len in 0..=256 {
            let slice = &data[..len];
            assert_eq!(crc32(slice, 0), crc32_optimized(slice, 0));
        }
    }
}
