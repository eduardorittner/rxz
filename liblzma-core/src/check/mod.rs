//! CRC32, CRC64, SHA-256 integrity checks

pub mod crc32;
pub mod crc64;
pub mod sha256;

pub use crc32::{crc32, crc32_optimized};
pub use crc64::{crc64, crc64_optimized};
pub use sha256::{sha256, sha256_init, sha256_update, sha256_finish, sha256_words, Sha256Context, SHA256_SIZE, SHA256_WORDS};

/// Check type enumeration matching C liblzma
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckType {
    None = 0,
    Crc32 = 1,
    Crc64 = 2,
    Sha256 = 3,
}

impl CheckType {
    /// Get the size of the check value in bytes
    pub fn size(self) -> usize {
        match self {
            CheckType::None => 0,
            CheckType::Crc32 => 4,
            CheckType::Crc64 => 8,
            CheckType::Sha256 => 32,
        }
    }

    /// Check if this check type is supported
    pub fn is_supported(self) -> bool {
        true // All check types are supported
    }
}

/// Generic check calculator that can handle any check type
pub struct CheckCalculator {
    check_type: CheckType,
    crc32_value: u32,
    crc64_data: Vec<u8>,
    sha256_context: Option<Sha256Context>,
}

impl CheckCalculator {
    /// Create a new check calculator for the given check type
    pub fn new(check_type: CheckType) -> Self {
        let sha256_context = if check_type == CheckType::Sha256 {
            Some(Sha256Context::new())
        } else {
            None
        };

        Self {
            check_type,
            crc32_value: 0,
            crc64_data: Vec::new(),
            sha256_context,
        }
    }

    /// Update the check with more data
    pub fn update(&mut self, data: &[u8]) {
        match self.check_type {
            CheckType::None => {}
            CheckType::Crc32 => {
                self.crc32_value = crc32(data, self.crc32_value);
            }
            CheckType::Crc64 => {
                // Accumulate data for CRC64 (crc crate doesn't support continuation)
                self.crc64_data.extend_from_slice(data);
            }
            CheckType::Sha256 => {
                if let Some(ref mut ctx) = self.sha256_context {
                    ctx.update(data);
                }
            }
        }
    }

    /// Get the final check value as bytes
    pub fn finish(self) -> Vec<u8> {
        match self.check_type {
            CheckType::None => vec![],
            CheckType::Crc32 => self.crc32_value.to_le_bytes().to_vec(),
            CheckType::Crc64 => {
                let crc = crc64(&self.crc64_data, 0);
                crc.to_le_bytes().to_vec()
            }
            CheckType::Sha256 => {
                let mut words = [0u32; SHA256_WORDS];
                if let Some(ctx) = self.sha256_context {
                    ctx.finalize(&mut words);
                }
                let mut result = Vec::with_capacity(32);
                for &word in &words {
                    result.extend_from_slice(&word.to_be_bytes());
                }
                result
            }
        }
    }

    /// Get the check type
    pub fn check_type(&self) -> CheckType {
        self.check_type
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_check_type_size() {
        assert_eq!(CheckType::None.size(), 0);
        assert_eq!(CheckType::Crc32.size(), 4);
        assert_eq!(CheckType::Crc64.size(), 8);
        assert_eq!(CheckType::Sha256.size(), 32);
    }

    #[test]
    fn test_check_type_supported() {
        assert!(CheckType::None.is_supported());
        assert!(CheckType::Crc32.is_supported());
        assert!(CheckType::Crc64.is_supported());
        assert!(CheckType::Sha256.is_supported());
    }

    #[test]
    fn test_crc32_calculator() {
        let mut calc = CheckCalculator::new(CheckType::Crc32);
        calc.update(b"Hello");
        calc.update(b" World");
        let result = calc.finish();
        
        assert_eq!(result.len(), 4);
        
        // Verify against direct calculation
        let expected = crc32(b"Hello World", 0);
        let actual = u32::from_le_bytes([result[0], result[1], result[2], result[3]]);
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_crc64_calculator() {
        let mut calc = CheckCalculator::new(CheckType::Crc64);
        calc.update(b"Hello");
        calc.update(b" World");
        let result = calc.finish();
        
        assert_eq!(result.len(), 8);
        
        // Verify against direct calculation of full data
        let expected = crc64(b"Hello World", 0);
        let actual = u64::from_le_bytes([
            result[0], result[1], result[2], result[3],
            result[4], result[5], result[6], result[7],
        ]);
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_sha256_calculator() {
        let mut calc = CheckCalculator::new(CheckType::Sha256);
        calc.update(b"Hello");
        calc.update(b" World");
        let result = calc.finish();
        
        assert_eq!(result.len(), 32);
        
        // Verify against direct calculation
        let expected = sha256(b"Hello World");
        assert_eq!(&result[..], &expected[..]);
    }

    #[test]
    fn test_none_calculator() {
        let mut calc = CheckCalculator::new(CheckType::None);
        calc.update(b"Hello World");
        let result = calc.finish();
        
        assert_eq!(result.len(), 0);
    }
}
