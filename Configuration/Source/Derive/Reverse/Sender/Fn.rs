//! # Derive::Reverse::Sender::Fn: Witness every requested reverse key in the Mountain sender files.
//!
//! ## Contract
//!
//! - `Fn`: Witness every requested reverse key in the Mountain sender files.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Reverse::Sender`; the parent module owns the shared
//!   contract.

/// Witness every requested reverse key in the Mountain sender files.
///
/// # Errors
///
/// Returns `Enum::IO` when a `.rs` file cannot be read.
pub fn Fn(
	LandRoot:&Path,

	Keys:&[String],
) -> Type<BTreeMap<String, Vec<String>>> {
	let Root = LandRoot.join(Mountain);

	let mut Files:Vec<PathBuf> = Vec::new();

	Walk(&Root, &mut Files);

	Files.sort();

	let mut Out:BTreeMap<String, Vec<String>> = BTreeMap::new();

	for File in Files {
		let Text = std::fs::read_to_string(&File).map_err(Enum::IO)?;

		if !Markers.iter().any(|Each| Text.contains(*Each)) {
			continue;
		}

		let Relative = Relative(&Root, &File);

		for Key in Keys {
			let Literal = format!("\"{Key}\"");

			if !Text.contains(Literal.as_str()) {
				continue;
			}

			let Entry = Out.entry(Key.to_string()).or_default();

			if !Entry.contains(&Relative) {
				Entry.push(Relative.clone());
			}
		}
	}

	for Each in Out.values_mut() {
		Each.sort();
	}

	Ok(Out)
}

use std::{
	collections::BTreeMap,
	path::{Path, PathBuf},
};

use crate::Derive::Reverse::Sender::Scan::Markers::Const as Markers;
use crate::Derive::Reverse::Sender::Scan::Mountain::Const as Mountain;
use crate::Derive::Reverse::Sender::Scan::Relative::Fn as Relative;
use crate::Derive::Reverse::Sender::Scan::Walk::Fn as Walk;
use crate::Runtime::Error::{Enum, Result::Type};
