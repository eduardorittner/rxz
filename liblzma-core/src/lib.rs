//! liblzma-core - Pure Rust implementation of LZMA/XZ compression
//!
//! This crate provides the core compression/decompression logic,
//! independent of C FFI concerns.

// Core modules (to be implemented in future phases)
pub mod format;
pub use format::block;
pub mod lzma2;
pub mod lzma1;
pub mod filters;
pub mod range_coder;
pub mod check;
pub mod index;
pub mod stream;
pub mod mt;
pub mod memlimit;

/// Core result type for liblzma operations
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LzmaResult {
    Ok,
    StreamEnd,
    NoProgress,
    MemError,
    MechError,
    BufError,
    ProgError,
    FormatError,
    OptionsError,
    UnsupportedError,
    DataError,
    MemlimitError,
}

impl From<LzmaResult> for i32 {
    fn from(result: LzmaResult) -> i32 {
        match result {
            LzmaResult::Ok => 0,
            LzmaResult::StreamEnd => 1,
            LzmaResult::NoProgress => 2,
            LzmaResult::MemError => 3,
            LzmaResult::MechError => 4,
            LzmaResult::BufError => 5,
            LzmaResult::ProgError => 6,
            LzmaResult::FormatError => 7,
            LzmaResult::OptionsError => 8,
            LzmaResult::UnsupportedError => 9,
            LzmaResult::DataError => 10,
            LzmaResult::MemlimitError => 11,
        }
    }
}
