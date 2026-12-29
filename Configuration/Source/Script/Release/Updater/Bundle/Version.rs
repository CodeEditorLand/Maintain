//! # Script::Release::Updater::Bundle::Version: The product version declared by the Tauri configuration.

/// The product version declared by the Tauri configuration.
pub(crate) fn Fn(Path:&Path) -> Type<String> {
	let Text = fs::read_to_string(Path).map_err(|Cause| {
		Enum::Refused(format!(
			"tauri configuration unreadable at {}: {Cause}",
			Path.display()
		))
	})?;

	let Value:serde_json::Value =
		serde_json::from_str(&Text).map_err(|Cause| {
			Enum::Refused(format!(
				"tauri configuration is not JSON at {}: {Cause}",
				Path.display()
			))
		})?;

	Hosted::JSON::Field::Str::Fn(&Value, "version")
		.map(|Each| Each.trim())
		.filter(|Each| !Each.is_empty())
		.map(|Each| Each.to_string())
		.ok_or_else(|| {
			Enum::Refused(format!(
				"tauri configuration has no version at {}",
				Path.display()
			))
		})
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Command;
