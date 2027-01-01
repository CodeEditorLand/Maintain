//! # Intake::Record::Client::RecordPath: the path of one content-addressed record
//!
//! ## Contract
//!
//! - `Struct::RecordPath(&self, Scope:&str, Identity:&str) -> Result<PathBuf>`:
//!   the path a content-addressed record lives at.
//!
//! ## Limits
//!
//! - One leaf of `Intake::Record::Client`; the parent module owns the shared
//!   contract.

impl RecordClient {

	/// The path a content-addressed record lives at.
	///
	/// # Errors
	///
	/// Returns `Err` when `Scope` is not `Map`, `Plan` or `Export`, or when
	/// `Identity` is not 64 lowercase hex characters.
	pub fn RecordPath(&self, Scope:&str, Identity:&str) -> Result<PathBuf> {
		match matches!(Scope, "Map" | "Plan" | "Export") {
			true => {},

			false => {
				return Err(format!("unknown knowledge scope: {}", Scope));
			},
		}

		match Identity.len() == 64
			&& Identity
				.bytes()
				.all(|Byte| matches!(Byte, b'0'..=b'9' | b'a'..=b'f'))

		{
			true => {},

			false => {
				return Err(
					"a record identity is 64 lowercase hex characters".into()
				);
			},
		}

		Ok(self
			.Store
			.join(Scope)
			.join("Construction")
			.join(format!("{}.redb", Identity)))
	}
}

use std::path::PathBuf;

use crate::Contract::Result::ContractResultType as Result;

use super::RecordClient;
