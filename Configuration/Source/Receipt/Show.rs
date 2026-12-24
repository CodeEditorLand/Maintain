//! # Receipt::Show: read a receipt and check its schema
//!
//! ## Contract
//!
//! - `Fn(Path) -> Result<Type::Struct, Fault::Enum>`: reads a receipt and
//!   checks its schema.
//! - Refuses an unreadable or unparsable receipt as `Fault::Enum::Read` and a
//!   schema other than `Schema::Const` as `Fault::Enum::Schema`.
//!
//! ## Limits
//!
//! - Does not validate `Subject`, `Variant` or `Verdict` content.

use std::path::Path;

use super::{Fault, Schema, Type};

/// Read a receipt and check its schema.
///
/// # Errors
///
/// Returns `Fault::Enum::Read` when the file cannot be read or parsed, and
/// `Fault::Enum::Schema` when its schema differs from `Schema::Const`.
pub fn Fn(Path:&Path) -> Result<Type::Struct, Fault::Enum> {
	let Text = std::fs::read_to_string(Path).map_err(|Each| {
		Fault::Enum::Read(format!("{}: {Each}", Path.display()))
	})?;

	let Receipt:Type::Struct = serde_json::from_str(&Text)
		.map_err(|Each| {
			Fault::Enum::Read(format!("{}: {Each}", Path.display()))
		})?;

	if Receipt.Schema != Schema::Const {
		return Err(Fault::Enum::Schema(Receipt.Schema));
	}

	Ok(Receipt)
}
