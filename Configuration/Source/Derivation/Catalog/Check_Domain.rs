//! # Derivation::Catalog::Check_Domain: shared check body with stage cache and stale reporting
//!
//! ## Contract
//!
//! - `Fn<D>(Root, Machine, Input) -> Result<Vec<String>, Error>`: the shared check body moved verbatim from `Catalog`; compares rendered artifacts without writing and names every stale or missing path.
//!
//! ## Limits
//!
//! - Shared helper leaf; per-domain behavior closures call it through `Catalog::Behavior`.

/// Shared check body: compare the rendered artifacts with disk without
/// writing and name every stale or missing path.
pub(crate) fn Fn<D: Hosted::Derivation::Domain>(
	Root: &Path,

	Machine: &Machine,

	Input: &D::Input,
) -> Result<Vec<String>, Error> {
	let ((Outcome, Cache, Why, Input_Digest, Output_Digest, Changed), Measured) =
		Hosted::Stage::Measure(|| {
			let Derived = match Machine.Derive::<D>(Input) {
				Ok(Derived) => Derived,

				Err(Why) => {
					return (
						Err(Why),
						Hosted::Stage::Cache_Status::Miss,
						Hosted::Stage::Why_Rebuilt::Unknown,
						None,
						None,
						false,
					);
				},
			};

			let Input_Digest = Derived.Key.0.clone();

			let Identity = Hosted::Stage::Cache::Identity::New(
				"maintain-derivation",
				D::ID,
				&format!("{}@{}", D::ID, D::VERSION),
			)
			.With_Input(&Input_Digest)
			.With_Configuration(
				&::Generator::Provenance::Digest::Configuration::Configuration_Digest::Fn(&[
					("stage", "maintain-derivation"),
					("machine", Machine.Version()),
				]),
			);

			let Manager = Hosted::Stage::Cache::Manager_Of(Root);

			let Probe =
				Hosted::Stage::Cache::Probe(&Manager, &Identity, |Outputs| {
					Hosted::Derivation::Verify_Stage_Outputs::<D>(
						Root,
						Input,
						&Derived.Value,
						Outputs,
					)
				});

			match Probe {
				Hosted::Stage::Cache::Probe::Hit(Marker) => {
					(
						Ok(Vec::new()),
						Hosted::Stage::Cache_Status::Hit,
						Hosted::Stage::Why_Rebuilt::Current,
						Some(Input_Digest),
						Some(Marker.Output_Digest),
						false,
					)
				},

				Hosted::Stage::Cache::Probe::Miss {
					Cache: Probed_Cache,
					Why: Probed_Why,
				} => {
					let Artifacts = D::Artifacts(Input, &Derived.Value);

					let Identity_Row = Hosted::Derivation::Output_Identity_Row::<
						D,
					>(&Derived.Value);

					let Emitted =
						Hosted::Derivation::Drift::Artifact::Check_Artifacts::Fn(&Artifacts);

					let Changed = Emitted.iter().any(|Each| Each.Changed);

					let Output = match &Identity_Row {
						Some(Row)
							if Artifacts.is_empty()
								&& Derived.Certificate.Outputs.is_empty() =>
						{
							Hosted::Stage::Cache::Digest_Outputs(
								std::slice::from_ref(Row),
							)
						},

						_ => {
							match Derived.Certificate.Outputs.is_empty() {
								true => {
									Hosted::Digest::Text::Fn(
										Derived.Key.As_Str(),
									)
								},

								false => {
									Hosted::Digest::Certificate_Rows::Fn(
										&Derived.Certificate.Outputs,
									)
								},
							}
						},
					};

					let (Cache, Why) =
						match Artifacts.is_empty() && Identity_Row.is_none() {
							true => {
								(
									Hosted::Stage::Cache_Status::Uncached,
									Hosted::Stage::Why_Rebuilt::Always_Run,
								)
							},

							false => (Probed_Cache, Probed_Why),
						};

					(
						Ok(Emitted
							.into_iter()
							.filter(|Each| Each.Changed)
							.map(|Each| {
								format!(
									"{}: stale or missing",
									Each.Path.display()
								)
							})
							.collect()),
						Cache,
						Why,
						Some(Input_Digest),
						Some(Output),
						Changed,
					)
				},
			}
		});

	let Detail = match &Outcome {
		Ok(_) => {
			let mut Detail =
				Hosted::Stage::Detail::New(Cache, Why).With_Changed(Changed);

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
		&format!("{}.Check", D::ID),
		"Element/Maintain/Configuration/Source/Derivation/Catalog.rs",
		Measured,
		Detail,
	);

	Outcome
}

use std::path::Path;

use Hosted::Derivation::{Domain as _, Error, Machine};
