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
pub fn Fn(Bytes:&[u8]) -> String {

	let mut Hasher = Sha256::new();

	Hasher.update(Bytes);

	Hasher
		.finalize()
		.iter()
		.map(|Byte| format!("{Byte:02x}"))
		.collect::<String>()
}

use sha2::{Digest, Sha256};
