//! # Receipt::Show: read a receipt and check its schema
//!
//! ## Contract
//!
//! - `Fn(Path) -> Result<Type::ReceiptReceipt, Fault::ReceiptFaultEnum>`: reads
//!   a receipt and checks its schema.
//! - Refuses an unreadable or unparsable receipt as
//!   `Fault::ReceiptFaultEnum::Read` and a schema other than `Schema::Const` as
//!   `Fault::ReceiptFaultEnum::Schema`.
//!
//! ## Limits
//!
//! - Does not validate `Subject`, `Variant` or `Verdict` content.

/// Read a receipt and check its schema.
///
/// # Errors
///
/// Returns `Fault::ReceiptFaultEnum::Read` when the file cannot be read or
/// parsed, and `Fault::ReceiptFaultEnum::Schema` when its schema differs from
/// `Schema::Const`.
pub fn Fn(
	Path: &Path,
) -> Result<Type::ReceiptReceipt, Fault::ReceiptFaultEnum> {
	let Handle = std::fs::File::open(Path).map_err(|Each| {
		Fault::ReceiptFaultEnum::Read(format!("{}: {Each}", Path.display()))
	})?;

	let Receipt: Type::ReceiptReceipt = serde_json::from_reader(
		std::io::BufReader::new(Handle),
	)
	.map_err(|Each| {
		Fault::ReceiptFaultEnum::Read(format!("{}: {Each}", Path.display()))
	})?;

	if Receipt.Schema != Schema::Const {
		return Err(Fault::ReceiptFaultEnum::Schema(Receipt.Schema));
	}

	Ok(Receipt)
}

use std::path::Path;

use super::{Fault, Schema, Type};
