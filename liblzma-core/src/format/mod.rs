//! .xz and .lzma format parsers

pub mod block;

pub use block::{
    block_header_size, block_header_encode, block_header_decode, block_header_size_decode,
    block_header_size_encode, block_uncompressed_size, block_total_size,
    filter_flags_size, filter_flags_encode, filter_flags_decode,
    BlockHeader, BlockResult, FilterOptions, FilterSpecificOptions,
    Lzma2Options, DeltaOptions, BcjOptions,
    BLOCK_HEADER_SIZE_MIN, BLOCK_HEADER_SIZE_MAX, LZMA_FILTERS_MAX,
    LZMA_FILTER_LZMA2, LZMA_FILTER_DELTA, LZMA_FILTER_X86, LZMA_FILTER_LZMA1,
    LZMA_FILTER_RESERVED_START, LZMA_DELTA_DIST_MIN, LZMA_DELTA_DIST_MAX,
};
