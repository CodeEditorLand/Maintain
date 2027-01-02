//! # Receipt::Persist: write a receipt document, canonically
//!
//! ## Contract
//!
//! - `Fn(Path, Receipt) -> Result<Type::ReceiptReceipt,
//!   Fault::ReceiptFaultEnum>`: writes a receipt document as pretty JSON plus a
//!   trailing newline and returns a clone.
//!
//! ## Limits
//!
//! - Does not validate the receipt; the caller owns its fields.

/// Write a receipt document, canonically.
pub(crate) fn Fn(
	Path: &Path,

	Receipt: &Type::ReceiptReceipt,
) -> Result<Type::ReceiptReceipt, Fault::ReceiptFaultEnum> {
	let Rendered =
		Hosted::Line::End::Fn(&serde_json::to_string_pretty(Receipt).map_err(
			|Each| Fault::ReceiptFaultEnum::Write(format!("{Each}")),
		)?);

	Hosted::File::Writes::WriteChanged::Fn(Path, &Rendered).map_err(|Each| {
		Fault::ReceiptFaultEnum::Write(format!("{}: {Each}", Path.display()))
	})?;

	Ok(Receipt.clone())
}

use std::path::Path;

use super::{Fault, Type};
