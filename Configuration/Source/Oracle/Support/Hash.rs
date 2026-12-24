//! # Oracle::Support::Hash: the lowercase hex SHA-256 of bytes
//!
//! ## Contract
//!
//! - `Fn(Bytes:&[u8]) -> String`: the lowercase hex SHA-256 of these bytes,
//!   delegated to `Hosted::Digest::Bytes::Fn`.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Support`; the parent module owns the shared contract.

/// The lowercase hex SHA-256 of these bytes.
pub(crate) fn Fn(Bytes:&[u8]) -> String {
	Hosted::Digest::Bytes::Fn(Bytes)
}
