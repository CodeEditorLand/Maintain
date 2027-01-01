//! # Update::Inventory::Tool::Inventory::Read: Read one inventory file, or an empty inventory when it is absent.

/// Read one inventory file, or an empty inventory when it is absent.
pub(crate) fn Fn(At:&Path) -> ErrorResultType<InventoryRequire> {

	serde_json::from_str(&M!(Take_Ok(
		Hosted::Scan::File::Text(At),

		Text,

		Cause,

		{
			match Cause.kind() {
				std::io::ErrorKind::NotFound => {
					return Ok(
						crate::Update::Inventory::Tool::Inventory::Empty::Fn(),
					);
				},

				_ => return Err(RuntimeErrorEnum::IO(Cause)),
			}
		}
	)))
	.map_err(|Cause| RuntimeErrorEnum::Manifest(format!("{}: {}", At.display(), Cause)))
}

use std::path::Path;

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};

use crate::Update::Inventory::Require::{
	Kind,
	InventoryRequire,
};
