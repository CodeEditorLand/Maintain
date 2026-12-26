//! # Gate::Check::Surface::Water_Check: `Water Selfcheck --WaterDir <LandRoot>/Element/Water/Target` (R19/R17):
//!
//! ## Contract
//!
//! - `Fn`: `Water Selfcheck --WaterDir <LandRoot>/Element/Water/Target`
//!   (R19/R17):
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Surface`; the parent module owns the shared
//!   contract.

/// `Water Selfcheck --WaterDir <LandRoot>/Element/Water/Target` (R19/R17):
/// Water owns canonical inference, so its selfcheck is part of the gate chain
/// alongside `CodegenCheck`.
pub fn Fn() -> Result<(), String> {

	let LandRoot =
		crate::Runtime::Root::Fn::Fn().map_err(|Each| Each.to_string())?;

	let Name = format!("Water{}", std::env::consts::EXE_SUFFIX);

	let Candidates = [
		LandRoot.join("Target").join("debug").join(&Name),

		LandRoot.join("Target").join("release").join(&Name),

		LandRoot
			.join("Element")
			.join("Water")
			.join("Target")
			.join("debug")
			.join(&Name),

		LandRoot
			.join("Element")
			.join("Water")
			.join("Target")
			.join("release")
			.join(&Name),
	];

	let Binary =
		Candidates.iter().find(|Each| Each.is_file()).cloned().ok_or_else(
			|| {
				format!(
					"Water binary missing; looked in {}",

					Candidates
						.iter()
						.map(|Each| Each.display().to_string())
						.collect::<Vec<_>>()
						.join(", ")
				)
			},
		)?;

	let WaterDir = LandRoot.join("Element").join("Water").join("Target");

	let Output = std::process::Command::new(&Binary)
		.arg("Selfcheck")
		.arg("--WaterDir")
		.arg(&WaterDir)
		.output()
		.map_err(|Each| format!("Water Selfcheck failed to start: {Each}"))?;

	if Output.status.success() {
		return Ok(());
	}

	let Stdout = String::from_utf8_lossy(&Output.stdout);

	let Stderr = String::from_utf8_lossy(&Output.stderr);

	let Tail = |Text:&str| {
		Text.lines()
			.rev()
			.take(6)
			.collect::<Vec<_>>()
			.into_iter()
			.rev()
			.collect::<Vec<_>>()
			.join(" | ")
	};

	Err(format!(
		"Water Selfcheck failed ({}): {}{}{}",

		Output.status,

		Tail(&Stdout),

		if Tail(&Stderr).is_empty() { "" } else { " | stderr: " },

		Tail(&Stderr)
	))
}
