//! # Derivation::TestBuild::Domain: the upstream test-build contract derivation domain (struct + impl)
//!
//! ## Contract
//!
//! - `Struct`: the former `TestBuild::Domain` unit struct and `impl DerivationDomain for Domain` verbatim.
//!
//! ## Limits
//!
//! - Domain implementation leaf only.

/// The upstream test-build contract domain.
pub struct Struct;

impl DerivationDomain for Struct {
	type Input = Input;

	type Output = Output;

	const ID: &'static str = Domain_ID;

	const VERSION: &'static str = Domain_Version;

	fn Fingerprint(Input: &Self::Input) -> Result<Fingerprint, Error> {
		let mut Fp = Fingerprint::New();

		Fp.Text(Self::ID);

		Fp.Text(Self::VERSION);

		for Row in ::Generator::Provenance::Digest::Declared::Inputs::Fn(&Input.Root, Inputs)
		{
			if Row.Kind == "Missing" || Row.SHA256.is_empty() {
				return Err(Error::Input(
					Self::ID,
					format!(
						"test-build contract input `{}` is missing or empty; \
						 restore it or update `Derivation::TestBuild::Inputs`",
						Row.Path
					),
				));
			}

			Fp.Text(&Row.Path);

			Fp.Text(&Row.Kind);

			Fp.Text(&Row.SHA256);

			Fp.U64(Row.Bytes);
		}

		Ok(Fp)
	}

	fn Derive(
		Input: &Self::Input,

		Context: &Context<'_>,
	) -> Result<Self::Output, Error> {
		let Root = &Input.Root;

		let Harness_Source = Read_Text(Root, Harness_Manifest_Relative)?;

		let Roots_Source = Read_Text(Root, Roots_Source_Relative)?;

		let Axis_Source = Read_Text(Root, Test_Axis_Relative)?;

		let Package_Source = Read_Text(Root, Package_Relative)?;

		let Applicability_Source = Read_Text(Root, Applicability_Relative)?;

		let mut Problems: Vec<String> = Vec::new();

		let (Harness_Files, Harness_Vendor_Files) =
			Check_Harness(Root, &Harness_Source, &mut Problems);

		let (Test_Dev_Dependencies, Test_Scripts) =
			Check_Package(&Package_Source, &mut Problems);

		let (Applicability_Rules, Applicability_Titles) =
			Check_Applicability(&Applicability_Source, &mut Problems);

		Check_Defaults(Root, &Axis_Source, &Roots_Source, &mut Problems);

		let Test_Programs = Check_Test_Programs(Root, &mut Problems);

		Problems.sort();

		Problems.dedup();

		for Problem in &Problems {
			Context.Finding(
				Severity::Error,
				"test-build-contract",
				Problem.clone(),
				None,
			);
		}

		Ok(Output {
			Harness_Files,
			Harness_Vendor_Files,
			Test_Dev_Dependencies,
			Test_Scripts,
			Applicability_Rules,
			Applicability_Titles,
			Test_Programs,
			Problems,
		})
	}

	fn Provenance(
		Input: &Self::Input,

		Output: &Self::Output,

		Certificate: &mut Certificate,
	) {
		Stamp(&Input.Root, Output, Certificate);
	}

	fn Encode(Output: &Self::Output) -> Option<Vec<u8>> {
		serde_json::to_vec(Output).ok()
	}

	fn Decode(Bytes: &[u8]) -> Option<Self::Output> {
		serde_json::from_slice(Bytes).ok()
	}

	fn Artifacts(Input: &Self::Input, Output: &Self::Output) -> Vec<Artifact> {
		match Certificate_Text(&Input.Root, Output) {
			Ok(Text) => {
				vec![Artifact::New(Input.Root.join(Certificate_Relative), Text)]
			},

			Err(_) => Vec::new(),
		}
	}
}


use super::Read_Text::Fn as Read_Text;
use super::Check_Harness::Fn as Check_Harness;
use super::Check_Package::Fn as Check_Package;
use super::Check_Applicability::Fn as Check_Applicability;
use super::Check_Test_Programs::Fn as Check_Test_Programs;
use super::Check_Defaults::Fn as Check_Defaults;
use super::Stamp::Fn as Stamp;
use super::Certificate_Text::Fn as Certificate_Text;
use super::Domain_ID::Const as Domain_ID;
use super::Domain_Version::Const as Domain_Version;
use super::Certificate_Relative::Const as Certificate_Relative;
use super::Harness_Manifest_Relative::Const as Harness_Manifest_Relative;
use super::Roots_Source_Relative::Const as Roots_Source_Relative;
use super::Test_Axis_Relative::Const as Test_Axis_Relative;
use super::Package_Relative::Const as Package_Relative;
use super::Applicability_Relative::Const as Applicability_Relative;
use super::Inputs::Const as Inputs;
use super::Input::Struct as Input;
use super::Output::Struct as Output;

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Hosted::{
	Certificate::Invariant,
	Derivation::{
		Artifact,
		Certificate,
		Context,
		Domain as DerivationDomain,
		Error,
		Finding,
		Fingerprint,
		Machine,
		Severity,
	},
};
