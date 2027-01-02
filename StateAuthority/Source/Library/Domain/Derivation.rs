//! # StateAuthority::Domain::Derivation: Hosted::Derivation::Domain implementation for the state-authority matrix
//!
//! File inputs fingerprint their raw bytes; directory inputs fingerprint through
//! their canonical Hosted tree digest (`Record/Manifest` row leaves).

impl Hosted::Derivation::Domain for super::Struct::Struct {
	type Input = Input;

	type Output = Output;

	const ID: &'static str = Domain_ID;

	const VERSION: &'static str = Version;

	fn Fingerprint(
		Input: &Self::Input,
	) -> Result<Hosted::Derivation::Fingerprint, Hosted::Derivation::Error>
	{
		let mut Fingerprint = Hosted::Derivation::Fingerprint::New();

		Fingerprint.Text(Self::ID);

		Fingerprint.Text(Self::VERSION);

		Fingerprint.Text(Generator);

		for &Relative in Inputs {
			Fingerprint.Text(Relative);

			let At = Input.Root.join(Relative);

			if At.is_dir() {
				let Digest = Input_Digest(&Input.Root, Relative).map_err(|Why| {
					Hosted::Derivation::Error::Input(Self::ID, Why)
				})?;

				Fingerprint.Text(&Digest);
			} else {
				Fingerprint.Path(&At)?;
			}
		}

		let MainThread_Rows = Store::Derived::Read::Fn(
			&Input.Root.join(Common::Profile::Layout::Build::StoreFile::Const),
			Store::Derived::Kind::DerivedKindEnum::MainThreadProtocol,
		)
		.map_err(|Why| Hosted::Derivation::Error::Input(Self::ID, Why))?;

		if MainThread_Rows.is_empty() {
			return Err(Hosted::Derivation::Error::Input(
				Self::ID,

				"no derived MainThreadProtocol rows; run Maintain Codegen MainThreadProtocol first"
					.to_string(),
			));
		}

		Fingerprint_Rows(&mut Fingerprint, &MainThread_Rows);

		Ok(Fingerprint)
	}

	fn Derive(
		Input: &Self::Input,

		_Context: &Hosted::Derivation::Context<'_>,
	) -> Result<Self::Output, Hosted::Derivation::Error> {
		Derive_Fn(&Input.Root)
			.map_err(|Why| Hosted::Derivation::Error::Fn(Self::ID, Why))
	}

	fn Encode(Output: &Self::Output) -> Option<Vec<u8>> {
		serde_json::to_vec(Output).ok()
	}

	fn Decode(Bytes: &[u8]) -> Option<Self::Output> {
		serde_json::from_slice(Bytes).ok()
	}

	fn Artifacts(
		Input: &Self::Input,

		Output: &Self::Output,
	) -> Vec<Hosted::Derivation::Artifact> {
		Artifacts_Fn(Input, Output)
	}
}

use crate::Constant::Identity::Domain_ID::Const as Domain_ID;
use crate::Constant::Identity::Generator::Const as Generator;
use crate::Constant::Identity::Version::Const as Version;
use crate::Constant::Inputs::Const as Inputs;
use crate::Derive::Fn as Derive_Fn;
use crate::Model::Input::Struct::Struct as Input;
use crate::Model::Report::Output::Struct::Struct as Output;
use crate::Render::Artifacts::Fn as Artifacts_Fn;
use crate::Support::Protocol::Fingerprint_Rows::Fn as Fingerprint_Rows;
use crate::Support::Source::Input_Digest::Fn as Input_Digest;
