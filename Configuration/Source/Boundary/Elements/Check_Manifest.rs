//! # Boundary::Elements::Check_Manifest: audit one generated tree manifest
//!
//! ## Contract
//!
//! - `Fn(Generated, Out)`: audits one Element's generated tree against its
//!   `.Water_Emit.json`.
//!
//! ## Limits
//!
//! - Reports violations into `Out`; a missing directory yields no violation.

use std::path::Path;

use super::super::Contract::ManifestName;
use super::super::Report::Relative_Text;

/// Audit one Element's generated tree against its `.Water_Emit.json`.
pub(in crate::Boundary) fn Fn(Generated:&Path, Out:&mut Vec<String>) {
	if !Generated.is_dir() {
		return;
	}

	let ManifestPath = Generated.join(ManifestName::Const);

	if !ManifestPath.is_file() {
		Out.push(format!(
			"{}: missing {}",
			Generated.display(),
			ManifestName::Const
		));

		return;
	}

	let Text = match std::fs::read_to_string(&ManifestPath) {
		Ok(Text) => Text,

		Err(Cause) => {
			Out.push(format!("{}: {Cause}", ManifestPath.display()));

			return;
		},
	};

	let Parsed:serde_json::Value = match serde_json::from_str(&Text) {
		Ok(Value) => Value,

		Err(Cause) => {
			Out.push(format!(
				"{}: invalid manifest: {Cause}",
				ManifestPath.display()
			));

			return;
		},
	};

	let Some(Files) = Parsed.get("files").and_then(serde_json::Value::as_array)
	else {
		Out.push(format!(
			"{}: manifest missing files array",
			ManifestPath.display()
		));

		return;
	};

	let mut Listed:Vec<String> = Vec::new();

	for Item in Files {
		match Item.as_str() {
			Some(Each) => Listed.push(Each.to_string()),

			None => {
				Out.push(format!(
					"{}: manifest file entry is not a string",
					ManifestPath.display()
				))
			},
		}
	}

	Listed.sort();

	Listed.dedup();

	for Relative in &Listed {
		if !Generated.join(Relative).is_file() {
			Out.push(format!(
				"{}: manifest lists missing file {Relative}",
				ManifestPath.display()
			));
		}
	}

	let mut Actual:Vec<String> =
		Hosted::Walk::FilesAnySkipping::Fn(Generated, &[], &[])
			.into_iter()
			.map(|Path| Relative_Text::Fn(Generated, &Path))
			.filter(|Relative| Relative != ManifestName::Const)
			.collect();

	Actual.sort();

	for Relative in Actual {
		if !Listed.contains(&Relative) {
			Out.push(format!(
				"{}: unlisted generated file {Relative}",
				ManifestPath.display()
			));
		}
	}
}
