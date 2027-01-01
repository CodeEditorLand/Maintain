//! # DeriveReverse::Reverse::Sender::Fn: Witness every requested reverse key in the Mountain sender files.
//!
//! ## Contract
//!
//! - `Fn`: Witness every requested reverse key in the Mountain sender files.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Sender`; the parent module owns the
//!   shared contract.

/// Witness every requested reverse key in the Mountain sender files.
///
/// # Errors
///
/// Returns `Enum::IO` when a `.rs` file cannot be read.
pub fn Fn(
	LandRoot: &Path,

	Keys: &[String],
) -> ErrorResultType<BBTreeMap<String, Vec<String>>> {
	let Root = LandRoot.join(Mountain);

	let mut Files: Vec<PathBuf> = Vec::new();

	Walk(&Root, &mut Files);

	Files.sort();

	let mut Out: BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	for File in Files {
		let Text =
			Hosted::Scan::File::Text(&File).map_err(RuntimeErrorEnum::IO)?;

		if !Markers.iter().any(|Each| Text.contains(*Each)) {
			continue;
		}

		let Relative = Relative(&Root, &File);

		for Key in Keys {
			if !Text.contains(format!("\"{Key}\"").as_str()) {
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

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::Reverse::Sender::Scan::{
	Markers::Const as Markers,
	Mountain::Const as Mountain,
	Relative::Fn as Relative,
	Walk::Fn as Walk,
};
