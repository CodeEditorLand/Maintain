//! # Test::Oracle::Evidence: Evidence cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `ByteOffsetsAreUTF8NotUTF16`,
//!   `EvidenceSpanSlicesTheDeclaredBytes`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Evidence/ByteOffsetsAreUTF8NotUTF16.rs"]
pub mod ByteOffsetsAreUTF8NotUTF16;

#[path = "Evidence/EvidenceSpanSlicesTheDeclaredBytes.rs"]
pub mod EvidenceSpanSlicesTheDeclaredBytes;
