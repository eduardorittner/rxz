//! SHA-256 implementation
//!
//! This module provides SHA-256 hash calculation.
//! We use the `sha2` crate for a well-tested implementation.

use sha2::{Digest, Sha256};

/// Size of SHA-256 output in bytes
pub const SHA256_SIZE: usize = 32;

/// Size of SHA-256 output in u32 words (for compatibility with C API)
pub const SHA256_WORDS: usize = 8;

/// SHA-256 context structure for incremental hashing
pub struct Sha256Context {
    hasher: Sha256,
}

impl Sha256Context {
    /// Create a new SHA-256 context
    pub fn new() -> Self {
        Self {
            hasher: Sha256::new(),
        }
    }

    /// Update the hash with more data
    pub fn update(&mut self, data: &[u8]) {
        self.hasher.update(data);
    }

    /// Finalize the hash and return the result as 8 u32 words
    pub fn finalize(self, output: &mut [u32; SHA256_WORDS]) {
        let result = self.hasher.finalize();
        // Convert bytes to u32 words (big-endian)
        for i in 0..SHA256_WORDS {
            output[i] = u32::from_be_bytes([
                result[i * 4],
                result[i * 4 + 1],
                result[i * 4 + 2],
                result[i * 4 + 3],
            ]);
        }
    }
}

impl Default for Sha256Context {
    fn default() -> Self {
        Self::new()
    }
}

/// Calculate SHA-256 hash of data
///
/// # Arguments
/// * `data` - Input data buffer
///
/// # Returns
/// SHA-256 hash as 32 bytes
#[inline]
pub fn sha256(data: &[u8]) -> [u8; SHA256_SIZE] {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let result = hasher.finalize();
    result.into()
}

/// Calculate SHA-256 hash and store as u32 words
///
/// # Arguments
/// * `data` - Input data buffer
/// * `output` - Output array of 8 u32 words
#[inline]
pub fn sha256_words(data: &[u8], output: &mut [u32; SHA256_WORDS]) {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let result = hasher.finalize();
    
    for i in 0..SHA256_WORDS {
        output[i] = u32::from_be_bytes([
            result[i * 4],
            result[i * 4 + 1],
            result[i * 4 + 2],
            result[i * 4 + 3],
        ]);
    }
}

/// Initialize SHA-256 context (for C FFI compatibility)
///
/// # Arguments
/// * `init` - Pointer to array of 8 u32 words to initialize
///
/// This function initializes the context with the SHA-256 IV values.
#[inline]
pub fn sha256_init(init: &mut [u32; SHA256_WORDS]) {
    // SHA-256 initial hash values (first 32 bits of fractional parts of square roots of first 8 primes)
    init[0] = 0x6a09e667;
    init[1] = 0xbb67ae85;
    init[2] = 0x3c6ef372;
    init[3] = 0xa54ff53a;
    init[4] = 0x510e527f;
    init[5] = 0x9b05688c;
    init[6] = 0x1f83d9ab;
    init[7] = 0x5be0cd19;
}

/// Update SHA-256 hash with data (for C FFI compatibility)
///
/// # Arguments
/// * `state` - Current hash state (8 u32 words)
/// * `data` - Input data buffer
///
/// Note: This is a simplified interface. For proper incremental hashing,
/// use Sha256Context instead.
#[inline]
pub fn sha256_update(state: &mut [u32; SHA256_WORDS], data: &[u8]) {
    // For the FFI interface, we compute the hash directly
    // The state array is used differently in the C API
    sha256_words(data, state);
}

/// Finalize SHA-256 hash (for C FFI compatibility)
///
/// # Arguments
/// * `state` - Hash state to finalize
/// * `output` - Output array for the final hash (8 u32 words)
#[inline]
pub fn sha256_finish(state: &[u32; SHA256_WORDS], output: &mut [u32; SHA256_WORDS]) {
    *output = *state;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sha256_empty() {
        // SHA-256 of empty string
        let expected = [
            0xe3, 0xb0, 0xc4, 0x42, 0x98, 0xfc, 0x1c, 0x14,
            0x9a, 0xfb, 0xf4, 0xc8, 0x99, 0x6f, 0xb9, 0x24,
            0x27, 0xae, 0x41, 0xe4, 0x64, 0x9b, 0x93, 0x4c,
            0xa4, 0x95, 0x99, 0x1b, 0x78, 0x52, 0xb8, 0x55,
        ];
        assert_eq!(sha256(&[]), expected);
    }

    #[test]
    fn test_sha256_simple() {
        // SHA-256 of "abc"
        let expected = [
            0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea,
            0x41, 0x41, 0x40, 0xde, 0x5d, 0xae, 0x22, 0x23,
            0xb0, 0x03, 0x61, 0xa3, 0x96, 0x17, 0x7a, 0x9c,
            0xb4, 0x10, 0xff, 0x61, 0xf2, 0x00, 0x15, 0xad,
        ];
        assert_eq!(sha256(b"abc"), expected);
    }

    #[test]
    fn test_sha256_words() {
        let data = b"abc";
        let mut output = [0u32; SHA256_WORDS];
        sha256_words(data, &mut output);
        
        // Expected as u32 words (big-endian)
        assert_eq!(output[0], 0xba7816bf);
        assert_eq!(output[1], 0x8f01cfea);
        assert_eq!(output[2], 0x414140de);
        assert_eq!(output[3], 0x5dae2223);
        assert_eq!(output[4], 0xb00361a3);
        assert_eq!(output[5], 0x96177a9c);
        assert_eq!(output[6], 0xb410ff61);
        assert_eq!(output[7], 0xf20015ad);
    }

    #[test]
    fn test_sha256_context() {
        let mut ctx = Sha256Context::new();
        ctx.update(b"Hello");
        ctx.update(b" World");
        
        let mut output = [0u32; SHA256_WORDS];
        ctx.finalize(&mut output);
        
        // Compare with direct hash
        let _direct = sha256(b"Hello World");
        let mut direct_words = [0u32; SHA256_WORDS];
        sha256_words(b"Hello World", &mut direct_words);
        
        assert_eq!(output, direct_words);
    }

    #[test]
    fn test_sha256_init() {
        let mut state = [0u32; SHA256_WORDS];
        sha256_init(&mut state);
        
        // Check IV values
        assert_eq!(state[0], 0x6a09e667);
        assert_eq!(state[1], 0xbb67ae85);
        assert_eq!(state[2], 0x3c6ef372);
        assert_eq!(state[3], 0xa54ff53a);
        assert_eq!(state[4], 0x510e527f);
        assert_eq!(state[5], 0x9b05688c);
        assert_eq!(state[6], 0x1f83d9ab);
        assert_eq!(state[7], 0x5be0cd19);
    }
}
