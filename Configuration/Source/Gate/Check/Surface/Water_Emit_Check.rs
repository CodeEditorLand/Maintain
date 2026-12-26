//! # Gate::Check::Surface::Water_Emit_Check: Water's `Emit --Check` (R22): the committed
//!
//! ## Contract
//!
//! - `Fn`: Water's `Emit --Check` (R22): the committed
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Surface`; the parent module owns the shared
//!   contract.

/// Water's `Emit --Check` (R22): the committed
/// `Mountain/Configuration/Generated/Water` tree must be what Water's generator
/// would write (emits to a temp tree and compares; ~410 files).
pub fn Fn() -> Result<(), String> {

	let LandRoot =
		crate::Runtime::Root::Fn::Fn().map_err(|Each| Each.to_string())?;

	let Mountain = LandRoot.join("Element/Mountain");

	let WaterDir = LandRoot.join("Element/Water/Target");

	// `Constructive::Binary::Fn` names `Target/debug/Water` without the host
	// executable suffix, so on Windows it never finds `Water.exe`; resolve the
	// suffixed candidate here and keep the old fallback only when absent.
	let Program = match crate::Gate::Check::Surface::Water_Binary::Fn(&LandRoot)

	{
		Some(Path) => Path.to_string_lossy().into_owned(),

		None => {
			Constructive::Requirement::Binary::Fn("Water", &LandRoot, false)
		},
	};

	let MountainText = Mountain.to_string_lossy().into_owned();

	let WaterText = WaterDir.to_string_lossy().into_owned();

	let Output = std::process::Command::new(&Program)
		.arg("Emit")
		.arg("--Mountain")
		.arg(&MountainText)
		.arg("--WaterDir")
		.arg(&WaterText)
		.arg("--Check")
		.output()
		.map_err(|Each| format!("water emit-check failed to start: {Each}"))?;

	if Output.status.success() {
		return Ok(());
	}

	Err(format!(
		"water emit-check failed: {} {}",

		String::from_utf8_lossy(&Output.stdout).trim(),

		String::from_utf8_lossy(&Output.stderr).trim()
	))
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};
