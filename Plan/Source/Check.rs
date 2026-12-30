//! # Plan::Check: read a plan and check its schema
//!
//! ## Contract
//!
//! - `Fn(Path) -> Result<Type::Struct, Fault::Enum>`: reads a plan and refuses
//!   a schema other than `Schema::Const`.
//!
//! ## Limits
//!
//! - Does not validate that `Variant` is non-empty or that `Inputs` contains
//!   distinct IDs.

/// Read a plan and check its schema.
///
/// # Errors
///
/// Returns `Fault::Enum::Read` when the file cannot be read or parsed, and
/// `Fault::Enum::Schema` when the declared schema is not `Schema::Const`.
pub fn Fn(Path:&Path) -> Result<Type::Struct, Fault::Enum> {
	let Handle = std::fs::File::open(Path).map_err(|Each| {
		Fault::Enum::Read(format!("{}: {Each}", Path.display()))
	})?;

	let Plan:Type::Struct =
		serde_json::from_reader(std::io::BufReader::new(Handle)).map_err(|Each| {
			Fault::Enum::Read(format!("{}: {Each}", Path.display()))
		})?;

	if Plan.Schema != Schema::Const {
		return Err(Fault::Enum::Schema(Plan.Schema));
	}

	Ok(Plan)
}

use std::path::Path;

use super::{Fault, Schema, Type};
