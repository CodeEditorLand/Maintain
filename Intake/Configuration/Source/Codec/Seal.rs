//! # Intake::Codec::Seal: the content address of a record
//!
//! ## Contract
//!
//! - `Fn<T:Serialize>(Record:&T) -> Result<String>`: the SHA-256 of the
//!   record's own JSON bytes; refuses a serialization failure.
//!
//! ## Limits
//!
//! - One leaf of `Intake::Codec`; the parent module owns the shared contract.

/// The content address of a record: the SHA-256 of its own JSON.
///
/// # Errors
///
/// Returns `Err` when `Record` cannot be serialized to JSON.
pub fn Fn<T: Serialize>(Record: &T) -> Result<String> {
	match serde_json::to_vec(Record) {
		Ok(It) => Ok(super::Hash::Fn(&It)),

		Err(Cause) => Err(Cause.to_string()),
	}
}

use serde::Serialize;

use crate::Contract::Result::ContractResultType as Result;
