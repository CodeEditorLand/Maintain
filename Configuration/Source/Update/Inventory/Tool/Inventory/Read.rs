//! # Update::Inventory::Tool::Inventory::Read: Read one inventory file, or an empty inventory when it is absent.

/// Read one inventory file, or an empty inventory when it is absent.
pub(crate) fn Fn(At:&Path) -> Type<Struct> {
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

				_ => return Err(Enum::IO(Cause)),
			}
		}
	)))
	.map_err(|Cause| Enum::Manifest(format!("{}: {}", At.display(), Cause)))
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use ::Generator::Runtime::Error::{Enum, Result::Type};
use ::Runtime::{Command, Pool};

use crate::Update::Inventory::Require::{Kind, Package, Status, Struct};
