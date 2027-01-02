//! # Derivation::Catalog::Test::File_Artifact: fixture deriving a value from a source file into one artifact
//!
//! ## Contract
//!
//! - `Domain`/`Input`/`Output` + `Hosted::Derivation::Domain`: fingerprints the source path, reads the file, and emits `file-artifact.txt` with the trimmed value.
//!
//! ## Limits
//!
//! - Test-only fixture.

pub(super) struct Domain;

#[derive(Clone)]
pub(super) struct Input {
	pub(super) Root: PathBuf,

	pub(super) Source: PathBuf,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Output {
	pub(super) Value: String,
}

impl Derivation_Domain for Domain {
	type Input = Input;

	type Output = Output;

	const ID: &'static str = "Maintain.Test.FileArtifact";

	const VERSION: &'static str = "1";

	fn Fingerprint(Input: &Self::Input) -> Result<Fingerprint, Error> {
		let mut Fp = Fingerprint::New();

		Fp.Text(Self::ID);

		Fp.Text(Self::VERSION);

		Fp.Path(&Input.Source)?;

		Ok(Fp)
	}

	fn Derive(
		Input: &Self::Input,

		_Context: &Context<'_>,
	) -> Result<Self::Output, Error> {
		let Value = Hosted::Scan::File::Text(&Input.Source)
			.map_err(|Why| Error::Fn(Self::ID, Why.to_string()))?;

		Ok(Output { Value: Value.trim().to_string() })
	}

	fn Encode(Output: &Self::Output) -> Option<Vec<u8>> {
		Some(Output.Value.as_bytes().to_vec())
	}

	fn Decode(Bytes: &[u8]) -> Option<Self::Output> {
		String::from_utf8(Bytes.to_vec())
			.ok()
			.map(|Value| Output { Value })
	}

	fn Artifacts(
		Input: &Self::Input,

		Output: &Self::Output,
	) -> Vec<Artifact> {
		vec![Artifact::New(
			Input.Root.join("file-artifact.txt"),
			Output.Value.clone(),
		)]
	}
}

use std::path::PathBuf;

use Hosted::Derivation::{Artifact, Context, Domain as Derivation_Domain, Error, Fingerprint};
