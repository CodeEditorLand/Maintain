//! # Test::Oracle::Evidence: Evidence cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `ByteOffsetsAreUtf8NotUtf16`,
//!   `EvidenceSpanSlicesTheDeclaredBytes`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Evidence/ByteOffsetsAreUtf8NotUtf16.rs"]
pub mod ByteOffsetsAreUtf8NotUtf16;

#[path = "Evidence/EvidenceSpanSlicesTheDeclaredBytes.rs"]
pub mod EvidenceSpanSlicesTheDeclaredBytes;
