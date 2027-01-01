//! # Fixture::Environment::Verify::SHA: The SHA-256 hex of one byte slice.
//!
//! ## Contract
//!
//! - `Fn`: The SHA-256 hex of one byte slice.
//!
//! ## Limits
//!
//! - One leaf of `Fixture::Environment::Verify`; the parent module owns the
//!   shared contract.

/// The SHA-256 hex of one byte slice.
pub fn Fn(Bytes: &[u8]) -> String { Hosted::Digest::Bytes::Fn(Bytes) }
