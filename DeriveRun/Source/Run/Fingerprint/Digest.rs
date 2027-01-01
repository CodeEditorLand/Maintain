//! # DeriveRun::Run::Fingerprint::Digest: FNV-1a over bytes through the shared digest owner
//!
//! ## Contract
//!
//! - `Fn`: FNV-1a over bytes delegated to `Hosted::Digest::Fnv64::Value::Fn`.
//!
//! ## Limits
//!
//! - One leaf of `DeriveRun::Run::Fingerprint`; the parent module owns the
//!   shared contract.

/// FNV-1a over bytes through the shared `Hosted::Digest::Fnv64::Value` owner.
///
/// A digest rather than a cryptographic hash, deliberately: this is an identity
/// for change detection inside one build, not a security boundary.
pub fn Fn(Bytes: &[u8]) -> u64 { Hosted::Digest::Fnv64::Value::Fn(Bytes) }
