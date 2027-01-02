//! # Derivation::ReactorDescriptors::Domain: the Reactor descriptor derivation domain type
//!
//! ## Contract
//!
//! - `Struct`: the former `ReactorDescriptors::Domain` struct and its impl verbatim.
//!
//! ## Limits
//!
//! - Data/type leaf only.

/// The Reactor descriptor derivation domain.
pub struct Struct;

impl Derivation_Domain for Struct {
	type Input = Input;

	type Output = Output;

	const ID: &'static str = Domain_ID;

	const VERSION: &'static str = Domain_Version;

	fn Fingerprint(Input: &Self::Input) -> Result<Fingerprint, Error> {
		use Hosted::Derivation::Incremental::Part;

		let mut Parts: Vec<Part> = Vec::with_capacity(Inputs.len() + 2);

		Parts.push(Part::Text(Self::ID));

		Parts.push(Part::Text(Self::VERSION));

		for Relative in Inputs {
			let Full = Input.Root.join(Relative);

			if Full.is_dir() {
				let (SHA256, Bytes) = Hosted::Digest::Tree::Directory(&Full)
					.map_err(|Why| {
						Error::Input(Self::ID, format!("{Relative}: {Why}"))
					})?;

				Parts.push(Part::Text(*Relative));

				Parts.push(Part::Text(&SHA256));

				Parts.push(Part::U64(Bytes));
			} else {
				Parts.push(Part::Labeled(*Relative, Full));
			}
		}

		Hosted::Derivation::Incremental::Fingerprint_Of(
			Self::ID,
			Self::VERSION,
			&Input.Root.to_string_lossy(),
			&Parts,
		)
	}

	fn Derive(
		Input: &Self::Input,

		Context: &Context<'_>,
	) -> Result<Self::Output, Error> {
		let Output =
			Derive_All(&Input.Root).map_err(|Why| Error::Fn(Self::ID, Why))?;

		for Problem in &Output.Problems {
			Context.Finding(
				Severity::Error,
				"reactor-descriptors",
				Problem.clone(),
				None,
			);
		}

		Ok(Output)
	}

	fn Encode(Output: &Self::Output) -> Option<Vec<u8>> {
		serde_json::to_vec(Output).ok()
	}

	fn Decode(Bytes: &[u8]) -> Option<Self::Output> {
		serde_json::from_slice(Bytes).ok()
	}

	fn Provenance(
		_Input: &Self::Input,

		Output: &Self::Output,

		Certificate: &mut Certificate,
	) {
		Stamp(Output, Certificate);
	}
}


use super::Stamp::Fn as Stamp;
use super::Derive_All::Fn as Derive_All;
use super::Domain_ID::Const as Domain_ID;
use super::Domain_Version::Const as Domain_Version;
use super::Inputs::Const as Inputs;
use super::Input::Struct as Input;
use super::Output::Struct as Output;

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use Hosted::Derivation::{
	Certificate,
	Context,
	Domain as Derivation_Domain,
	Error,
	Fingerprint,
	Severity,
};
