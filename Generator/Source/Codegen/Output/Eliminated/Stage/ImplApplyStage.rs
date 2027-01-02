//! # Codegen::Output::Eliminated::Stage::ImplApplyStage: the `Apply::Stage` trait impl
//!
//! ## Contract
//!
//! - `impl Store::Build::Generation::Effect::Apply::Stage for Struct`: asks the
//!   shared `Eliminate::Stage::Emit::Cache` under `Eliminated::Variant` first;
//!   a hit (recorded raw-input digest and existing output digest match) skips
//!   forming, validation and saving and reports unchanged. On a miss it forms
//!   and stamps one generated text through `Eliminated::Fn` and the shared
//!   validation gate, writes or compares it, and records the final output
//!   digest on a real run; a dry run never records or refreshes.
//!
//! ## Limits
//!
//! - Does not type-check Rust, JSON, Markdown, JavaScript or JSX; the
//!   TypeScript extensions pass through the tsrs gate and JavaScript keeps the
//!   `Eliminate` error-count guard.

impl Store::Build::Generation::Effect::Apply::Stage::ApplyStageTrait
	for super::Contract::StageContract
{
	fn Write(
		&self,

		At: &Path,

		Bytes: &[u8],

		Producer: &str,
	) -> Result<bool, String> {
		let Text = String::from_utf8_lossy(Bytes);

		let Decision = Eliminate::Stage::Emit::Cache::Decide(
			At,
			&Text,
			Producer,
			super::super::Variant,
			false,
		);

		if matches!(&Decision, Some(Each) if Each.Hit()) {
			return Ok(false);
		}

		let Final = super::super::Prepare::Fn(At, &Text, Producer)?;

		let Changed = M!(
			(Hosted::File::Writes::WriteChanged::Fn(At, &Final))
				|> Context(At.display())
		)?;

		if let Some(Decision) = &Decision {
			Decision.Commit(&Final);
		}

		Ok(Changed)
	}

	fn Changed(
		&self,

		At: &Path,

		Bytes: &[u8],

		Producer: &str,
	) -> Result<bool, String> {
		let Text = String::from_utf8_lossy(Bytes);

		let Decision = Eliminate::Stage::Emit::Cache::Decide(
			At,
			&Text,
			Producer,
			super::super::Variant,
			true,
		);

		if matches!(&Decision, Some(Each) if Each.Hit()) {
			return Ok(false);
		}

		let Final = super::super::Prepare::Fn(At, &Text, Producer)?;

		let Same = match std::fs::File::open(At) {
			Ok(_) => Hosted::File::Writes::Same::Fn(At, Final.as_bytes()),

			Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => {
				return Ok(true);
			},

			Err(Cause) => {
				return Err(format!("{}: {Cause}", At.display()));
			},
		};

		Ok(!Same)
	}

	fn Delete(&self, At: &Path) -> Result<bool, String> {
		match std::fs::remove_file(At) {
			Ok(()) => Ok(true),

			Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => {
				Ok(false)
			},

			Err(Cause) => Err(format!("{}: {Cause}", At.display())),
		}
	}
}

use std::path::Path;
