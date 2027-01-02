//! # Derivation::Catalog::Test::Conditional: fixture emitting an artifact only when requested
//!
//! ## Contract
//!
//! - `Domain`/`Input` + `Hosted::Derivation::Domain`: returns `"conditional"` and conditionally emits `conditional.txt` based on `Input.Emit`.
//!
//! ## Limits
//!
//! - Test-only fixture.

pub(super) struct Domain;

#[derive(Clone)]
pub(super) struct Input {
	pub(super) Root: PathBuf,

	pub(super) Emit: bool,
}

impl Derivation_Domain for Domain {
	type Input = Input;

	type Output = String;

	const ID: &'static str = "Maintain.Test.ConditionalZeroArtifact";

	const VERSION: &'static str = "1";

	fn Fingerprint(_Input: &Self::Input) -> Result<Fingerprint, Error> {
		let mut Fp = Fingerprint::New();

		Fp.Text(Self::ID);

		Fp.Text(Self::VERSION);

		Ok(Fp)
	}

	fn Derive(
		_Input: &Self::Input,

		_Context: &Context<'_>,
	) -> Result<Self::Output, Error> {
		Ok(String::from("conditional"))
	}

	fn Encode(Output: &Self::Output) -> Option<Vec<u8>> {
		Some(Output.as_bytes().to_vec())
	}

	fn Artifacts(
		Input: &Self::Input,

		Output: &Self::Output,
	) -> Vec<Artifact> {
		match Input.Emit {
			true => {
				vec![Artifact::New(
					Input.Root.join("conditional.txt"),
					Output.clone(),
				)]
			},

			false => Vec::new(),
		}
	}
}

use std::path::PathBuf;

use Hosted::Derivation::{Artifact, Context, Domain as Derivation_Domain, Error, Fingerprint};
