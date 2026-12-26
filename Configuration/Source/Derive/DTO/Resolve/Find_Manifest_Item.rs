//! # Derive::DTO::Resolve::Find_Manifest_Item: Find the item index one manifest name names in one family.
//!
//! ## Contract
//!
//! - `Fn`: Find the item index one manifest name names in one family.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Resolve`; the parent module owns the shared
//!   contract.

/// Find the item index one manifest name names in one family.
pub(crate) fn Fn(Items:&[Raw_Item], Name:&str) -> Result<usize, String> {

	if let Some(Index) = Items.iter().position(|Each| Each.Key == Name) {
		return Ok(Index);
	}

	let Parts:Vec<&str> = Name.split("::").collect();

	let Final = *Parts.last().unwrap_or(&Name);

	let Prefix = if Parts.len() > 1 {
		Some(Parts[..Parts.len() - 1].join("::"))
	} else {
		None
	};

	let Matches:Vec<usize> = Items
		.iter()
		.enumerate()
		.filter(|(_, Each)| {
			if {
				let Eliminated:Vec<&str> = Each.Key.split("::").collect();

				Eliminated
			}
			.last()
			.copied()

				!= Some(Final)

			{
				return false;
			}

			match &Prefix {
				Some(Prefix) => Each.Key.starts_with(&format!("{Prefix}::")),

				None => true,
			}
		})
		.map(|(Index, _)| Index)
		.collect();

	if Matches.len() == 1 {
		return Ok(Matches[0]);
	}

	if Matches.len() > 1 {
		return Err(format!(
			"manifest DTO `{Name}` is ambiguous: {}",

			Matches
				.iter()
				.map(|Index| Items[*Index].Key.clone())
				.collect::<Vec<_>>()
				.join(", ")
		));
	}

	Err(format!("manifest DTO `{Name}` resolves to no declared item"))
}

use syn::{
	Attribute,
	Fields,
	GenericArgument,
	Item,
	Lit,
	LitStr,
	PathArguments,
	Type,
	parse::Parser as _,
};

use crate::Derive::DTO::Raw::Raw_Item::Struct as Raw_Item;
