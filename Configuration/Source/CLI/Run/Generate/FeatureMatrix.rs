//! # CLI::Run::Generate::FeatureMatrix: derive, emit or check the feature matrix
//!
//! ## Contract
//!
//! - `Fn(Check) -> Type<()>`: the `FeatureMatrix` verb over the shared
//!   `Hosted::Derivation::Machine` and the `FeatureMatrix::Derive::Domain`
//!   adapter:
//!   - default: `Machine::Emit::<Domain>` derives the matrix and writes
//!     `.config/land/generated/feature-matrix/{FeatureMatrix.json,Certificate.
//!     json}` only when bytes differ, printing the changed-artifact count;
//!   - `--Check`: `Machine::Derive::<Domain>` recomputes in memory and compares
//!     every rendered artifact with the committed file; writes nothing and
//!     refuses with the stale/missing paths when any differs.
//! - `MUST` keep all parsing/joining/rendering in `FeatureMatrix::Derive` and
//!   the engine; this handler only maps the verb to `Derive`/`Emit`.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the derivation lives in
//!   `crate::FeatureMatrix::Derive`.
//! - Exit status is 1 on a stale `--Check` (via `Enum::Refused`).

/// Derive, emit or check the feature matrix artifacts.
pub fn Fn(Check:bool) -> Type<()> {
	let LandRoot = Root::Fn::Fn()?;

	match Check {
		true => crate::Facts::Ensure::Check(&LandRoot),
		false => crate::Facts::Ensure::Auto(&LandRoot),
	}
	.map_err(crate::Runtime::Error::Enum::Refused)?;

	let Machine = crate::Derivation::Catalog::Shared_Machine();

	let Input = crate::FeatureMatrix::Derive::Input::New(LandRoot);

	if Check {
		let Outcome = Machine
			.Derive::<crate::FeatureMatrix::Derive::Domain>(&Input)
			.map_err(|Why| {
				crate::Runtime::Error::Enum::Refused(Why.to_string())
			})?;

		let Artifacts = <crate::FeatureMatrix::Derive::Domain as Hosted::Derivation::Domain>::Artifacts(
			&Input,
			&Outcome.Value,
		);

		let mut Problems:Vec<String> = Vec::new();

		for Each in Artifacts {
			match std::fs::read_to_string(&Each.Path) {
				Ok(Text) if Text == Each.Text => {},

				Ok(_) => {
					Problems.push(format!("{}: stale", Each.Path.display()))
				},

				Err(_) => {
					Problems.push(format!("{}: missing", Each.Path.display()))
				},
			}
		}

		if !Problems.is_empty() {
			return Err(crate::Runtime::Error::Enum::Refused(format!(
				"feature matrix artifacts are stale: {}",
				Problems.join("; ")
			)));
		}

		println!("feature matrix: current");

		return Ok(());
	}

	let Emission = Machine
		.Emit::<crate::FeatureMatrix::Derive::Domain>(&Input)
		.map_err(|Why| crate::Runtime::Error::Enum::Refused(Why.to_string()))?;

	let Changed = Emission.Emitted.iter().filter(|Each| Each.Changed).count();

	println!("feature matrix: {Changed} artifact(s) changed");

	Ok(())
}

use crate::Runtime::{Error::Result::Type, Root};
