//! # Derive::Run::Fingerprint::Digest: FNV-1a over bytes: a deterministic digest with no dependency.
//!
//! ## Contract
//!
//! - `Fn`: FNV-1a over bytes: a deterministic digest with no dependency.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Run::Fingerprint`; the parent module owns the shared
//!   contract.

/// FNV-1a over bytes: a deterministic digest with no dependency.
///
/// A digest rather than a cryptographic hash, deliberately: this is an identity
/// for change detection inside one build, not a security boundary.
pub(crate) fn Fn(Bytes:&[u8]) -> u64 {

	let mut Hash:u64 = 0xCBF2_9CE4_8422_2325;

	for Each in Bytes {
		Hash ^= u64::from(*Each);

		Hash = Hash.wrapping_mul(0x0000_0100_0000_01B3);
	}

	Hash
}
