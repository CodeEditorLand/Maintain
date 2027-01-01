//! # CodegenDTO::Generator::DTO::Fn: emit the generated Sky DTO declarations and Mountain aliases
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: run the shared
//!   `Derivation::DTO::Domain` through `Hosted::Derivation::Machine`. A dry run
//!   calls `Machine::Check` (read-only) and reports whether any rendered
//!   artifact differs from disk; a real run calls `Machine::Emit`
//!   (write-if-changed, atomic), publishes the typed `CrossLanguage` rows to
//!   `Target/Knowledge.redb` through `Contract::Derived::Publish`, and reports
//!   whether any artifact changed.
//! - `MUST` read the DTO facts from `DeriveDTO::DTO`, never from a second DTO
//!   list (mechanism: one `Domain`, one `Project`).
//! - The DTO domain probes the shared `Hosted::Stage::Cache` per family and
//!   contract artifact before rendering through `Emit::Skip::Begin`; a real
//!   emit (`!DryRun`) marks the input `Record` so a miss records the pre-render
//!   marker after its one tsrs gate, while a check or dry run never records.
//! - `MUST NOT` write in a dry run (mechanism: `Machine::Check` never writes).
//! - After the emission or check, `CodegenOutput::Output::Prune::Fn` deletes
//!   every file under the Sky and Mountain DTO output directories that the
//!   current artifact set does not emit, so a removed DTO family leaves no
//!   stale module behind; a dry run reports stale files without deleting them.
//! - Refuses a derivation, render, parse, type-check or write failure as
//!   `Enum::Manifest`.
//!
//! ## Limits
//!
//! - A serde-tagged data enum is declared as the union of its payload types;
//!   the discriminant key stays with the Rust serde attribute.
//! - Rendering is the legacy single implementation (`RenderTs` / `RenderRust`);
//!   this module only routes it through the derivation machine.

/// Emit the generated Sky DTO declarations and Mountain DTO aliases.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the DTO domain cannot be derived, rendered,
/// type-checked, compared or written.
pub fn Fn(LandRoot: &Path, DryRun: bool) -> ErrorResultType<bool> {
	let Input =
		crate::Derivation::DTO::Input::New(LandRoot).With_Record(!DryRun);

	let Machine = Hosted::Derivation::Machine::New();

	if DryRun {
		let Checked = Machine
			.Check::<crate::Derivation::DTO::Domain>(&Input)
			.map_err(Refusal)?;

		let Changed = Checked.iter().any(|Each| Each.Changed);

		let Pruned = Prune_Directories(LandRoot, &Checked, DryRun)?;

		return Ok(Changed || Pruned);
	}

	let Emission = Machine
		.Emit::<crate::Derivation::DTO::Domain>(&Input)
		.map_err(Refusal)?;

	let Pruned = Prune_Directories(LandRoot, &Emission.Emitted, DryRun)?;

	::CodegenContract::Contract::Derived::Publish(LandRoot).map_err(|Why| {
		RuntimeErrorEnum::Manifest(format!("dto derived store: {Why}"))
	})?;

	Ok(Emission.Emitted.iter().any(|Each| Each.Changed) || Pruned)
}

/// Delete stale family files under the two generated DTO output directories
/// that the current artifact set no longer emits.
fn Prune_Directories(
	LandRoot: &Path,

	Emitted: &[Hosted::Derivation::Emitted],

	DryRun: bool,
) -> ErrorResultType<bool> {
	let mut Changed = false;

	for Directory in [
		crate::Derivation::DTO::Sky_Output_Directory,
		crate::Derivation::DTO::Mountain_Output_Directory,
	] {
		let Prefix = format!("{Directory}/");

		let mut Keep: Vec<String> = Vec::new();

		for Each in Emitted {
			let Relative = Hosted::Path::Relative::Fn(LandRoot, &Each.Path)
				.unwrap_or_default();

			if let Some(Name) = Relative.strip_prefix(Prefix.as_str()) {
				Keep.push(Name.to_string());
			}
		}

		Changed |= ::CodegenOutput::Output::Prune::Fn(
			&LandRoot.join(Directory),
			&Keep,
			DryRun,
			"dto",
		)?;
	}

	Ok(Changed)
}

fn Refusal(Each: Hosted::Derivation::Error) -> RuntimeErrorEnum {
	RuntimeErrorEnum::Manifest(format!("dto: {Each}"))
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
