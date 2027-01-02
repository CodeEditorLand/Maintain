//! # Provenance::Digest::Declared::Vocabulary: Maintain ledger vocabulary adapter module
//!
//! ## Contract
//!
//! - Declares `Struct`: the Maintain ledger policy adapter implementing
//!   `Hosted::Certificate::Declared::Vocabulary` with declared path cleaning,
//!   pathish classification and output commit policy.
//!
//! ## Limits
//!
//! - Declaration router only; the adapter lives in `Vocabulary/Struct`.

pub mod Struct;
