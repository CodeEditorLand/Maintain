//! # Derivation::Catalog::Emit_Domain: shared emit body with stage cache and verified identity
//!
//! ## Contract
//!
//! - `Fn<D>(Root, Machine, Input) -> Result<Vec<Emitted>, Error>`: the shared emit body moved verbatim from `Catalog`; records stage telemetry under `Derivation/Catalog.rs` and preserves the verified identity/marker behavior.
//!
//! ## Limits
//!
//! - Shared helper leaf; per-domain behavior closures call it through `Catalog::Behavior`.

/// Shared emit body: write-if-changed through the engine, returning the
/// per-artifact report.
pub(crate) fn Fn<D: Hosted::Derivation::Domain>(
	Root: &Path,

	Machine: &Machine,

	Input: &D::Input,
) -> Result<Vec<Emitted>, Error> {
	let ((Outcome, Cache, Why, Input_Digest, Output_Digest), Measured) =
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

			let Probe = Hosted::Stage::Cache::Probe_Restore(
				&Manager,
				Root,
				&Identity,
				|Outputs| {
					Hosted::Derivation::Verify_Stage_Outputs::<D>(
						Root,
						Input,
						&Derived.Value,
						Outputs,
					)
				},
			);

			match Probe {
				Hosted::Stage::Cache::Probe::Hit(Marker) => {
					// Identity rows name the derived output, not an artifact
					// path; only file rows reconstruct emitted paths.
					let Emitted = Marker
						.Outputs
						.iter()
						.filter(|Each| {
							Hosted::Derivation::Output_Identity_Domain(&Each.At)
								.is_none()
						})
						.map(|Each| {
							Emitted {
								Path: match Path::new(&Each.At).is_absolute() {
									true => PathBuf::from(&Each.At),

									false => Root.join(&Each.At),
								},

								Changed: false,
							}
						})
						.collect();

					(
						Ok(Emitted),
						Hosted::Stage::Cache_Status::Hit,
						Hosted::Stage::Why_Rebuilt::Current,
						Some(Input_Digest),
						Some(Marker.Output_Digest),
					)
				},

				Hosted::Stage::Cache::Probe::Miss {
					Cache: Probed_Cache,
					Why: Probed_Why,
				} => {
					let Outcome = Machine.Emit::<D>(Input);

					let mut Output_Digest = None;

					let mut Cache = Probed_Cache;

					let mut Why = Probed_Why;

					if let Ok(Emission) = &Outcome {
						// Record every emitted artifact path, with an empty
						// digest when the file cannot be digested: omitting a
						// path would let a partial emission become a hit.
						// A zero-artifact derivation records its verified
						// output digest row instead of an empty list, so the
						// marker can only hit when the freshly derived value
						// still matches. A domain with neither artifacts nor
						// a verifiable output identity stays uncached.
						let Outputs:Vec<Hosted::Stage::Cache::Output> =
							match Emission.Emitted.is_empty() {
								true => {
									Hosted::Derivation::Output_Identity_Row::<D>(
										&Emission.Value,
									)
									.into_iter()
									.collect()
								},

								false => Emission
									.Emitted
									.iter()
									.map(|Each| {
										Hosted::Stage::Cache::Output {
											At:Hosted::Path::Relative::Fn(Root, &Each.Path)
												.unwrap_or_else(|| {
													Each
														.Path
														.to_string_lossy()
														.into_owned()
												}),

											Digest:Hosted::Digest::File::Fn(
												&Each.Path,
											)
											.unwrap_or_default(),
										}
									})
									.collect(),
							};

						if Outputs.is_empty() {
							Cache = Hosted::Stage::Cache_Status::Uncached;

							Why = Hosted::Stage::Why_Rebuilt::Always_Run;
						} else {
							let Digest =
								Hosted::Stage::Cache::Digest_Outputs(&Outputs);

							let Marker = Hosted::Stage::Cache::Marker::New(
								D::ID,
								&Identity,
								&Digest,
								Outputs,
							);

							let _ = Hosted::Stage::Cache::Record(
								&Manager, Root, &Identity, &Marker,
							);

							Output_Digest = Some(Digest);
						}
					}

					(
						Outcome.map(|Emission| Emission.Emitted),
						Cache,
						Why,
						Some(Input_Digest),
						Output_Digest,
					)
				},
			}
		});

	let Detail = match &Outcome {
		Ok(Emitted) => {
			let Changed = Emitted.iter().any(|Each| Each.Changed);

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
		D::ID,
		"Element/Maintain/Configuration/Source/Derivation/Catalog.rs",
		Measured,
		Detail,
	);

	Outcome
}

use std::path::{Path, PathBuf};

use Hosted::Derivation::{Domain as _, Emitted, Error, Machine};
