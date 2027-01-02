//! # StateAuthority::Derived::Publish: derive and publish the typed StateAuthority rows to Target/Knowledge.redb

/// Derive and publish the typed StateAuthority rows to `Target/Knowledge.redb`.
pub fn Fn(Root: &std::path::Path) -> Result<usize, String> {
	let ((Outcome, Cache, Why, Input_Digest, Output_Digest), Measured) =
		Hosted::Stage::Measure(|| {
			let Input_Digest = Hosted::Derivation::Machine::New()
				.Key_Of::<Domain>(&Input::New(Root))
				.ok()
				.map(|Key| Key.0);

			let Section =
				Common::Profile::Layout::Build::StoreFile::Selector(
					"DerivedStateAuthority",
				);

			let Identity = Input_Digest.as_deref().map(|Input| {
				Hosted::Stage::Cache::Identity::New(
					"maintain-state-authority",
					"publish",
					&format!("{}@{}@{}", Domain_ID, Version, Generator),
				)
				.With_Input(Input)
				.With_Configuration(
					&::Generator::Provenance::Digest::Configuration::Configuration_Digest::Fn(&[
						("stage", "maintain-state-authority-publish"),
						("section", Section.as_str()),
					]),
				)
			});

			let Manager = Hosted::Stage::Cache::Manager_Of(Root);

			let Decision = match &Identity {
				Some(Identity) => {
					Hosted::Stage::Cache::Probe_Restore_With(
						&Manager,
						Root,
						Identity,
						|Outputs| {
							::Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
							Root, Outputs,
						)
						},
						|Output, Bytes| {
							::Generator::Provenance::Digest::Section::Restore_Stage::Fn(
							Root, Output, Bytes,
						)
						},
					)
				},

				None => {
					Hosted::Stage::Cache::Probe::Miss {
						Cache: Hosted::Stage::Cache_Status::Uncached,

						Why: Hosted::Stage::Why_Rebuilt::Uncacheable,
					}
				},
			};

			if let Hosted::Stage::Cache::Probe::Hit(Marker) = &Decision {
				return (
					Ok(0),
					Hosted::Stage::Cache_Status::Hit,
					Hosted::Stage::Why_Rebuilt::Current,
					Input_Digest,
					Some(Marker.Output_Digest.clone()),
				);
			}

			let (Cache, Why) = (Decision.Cache(), Decision.Why());

			let Output = match Derive_Fn(Root) {
				Ok(Output) => Output,

				Err(Why) => {
					return (
						Err(Why),
						Cache,
						Hosted::Stage::Why_Rebuilt::Unknown,
						Input_Digest,
						None,
					);
				},
			};

			let Outcome = Publish_To(
				&Root.join(Common::Profile::Layout::Build::StoreFile::Const),
				&Output,
			);

			let mut Output_Digest = None;

			if Outcome.is_ok() {
				if let Some(Identity) = &Identity {
					let Outputs =
						::Generator::Provenance::Digest::Declared::Outputs::Fn(
							Root,
							&[Section.as_str()],
						);

					let Digest = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

					let Marker = Hosted::Stage::Cache::Marker::New(
						"Maintain.StateAuthority",
						Identity,
						&Digest,
						Outputs,
					);

					let _ = Hosted::Stage::Cache::Record_With(
						&Manager,
						Root,
						Identity,
						&Marker,
						|Output| {
							::Generator::Provenance::Digest::Section::Read_Stage::Fn(
								Root, Output,
							)
						},
					);

					Output_Digest = Some(Digest);
				}
			}

			(Outcome, Cache, Why, Input_Digest, Output_Digest)
		});

	let Detail = match &Outcome {
		Ok(Rows) => {
			let mut Detail =
				Hosted::Stage::Detail::New(Cache, Why).With_Changed(*Rows > 0);

			if let Some(Digest) = Input_Digest {
				Detail = Detail.With_Input(Digest);
			}

			if let Some(Digest) = Output_Digest {
				Detail = Detail.With_Output(Digest);
			}

			Detail
		},

		Err(_) => {
			let mut Detail = Hosted::Stage::Detail::New(
				Cache,
				Hosted::Stage::Why_Rebuilt::Unknown,
			)
			.With_Success(false);

			if let Some(Digest) = Input_Digest {
				Detail = Detail.With_Input(Digest);
			}

			Detail
		},
	};

	::Generator::Stage::Record(
		"Maintain.StateAuthority",
		"Element/Maintain/StateAuthority/Source/Library.rs",
		Measured,
		Detail,
	);

	Outcome
}

use crate::Constant::Identity::Domain_ID::Const as Domain_ID;
use crate::Constant::Identity::Generator::Const as Generator;
use crate::Constant::Identity::Version::Const as Version;
use crate::Derive::Fn as Derive_Fn;
use crate::Derived::Publish_To::Fn as Publish_To;
use crate::Domain::Struct::Struct as Domain;
use crate::Model::Input::Struct::Struct as Input;
