//! # Manual::Run: the `Maintain Manual` command
//!
//! ## Contract
//!
//! - `Fn(LandRoot, DryRun, Check) -> Result<bool, String>`: build the catalog,
//!   render every page and icon set, and write or check the generated manual;
//!   returns whether anything changed.
//! - The writing run (`!DryRun && !Check`) is wrapped by the shared
//!   content-addressed stage cache: the input digest is the rendered catalog
//!   JSON digest (the catalog already projects the route tables, profiles,
//!   configuration, pairings, templates and icon recipes), the generator is
//!   `Maintain.Manual@<package version>` and the configuration is the stage id
//!   and manual root. A hit requires the recorded `Documentation/Manual` tree
//!   digest to match the current tree; the command then returns `Ok(false)`
//!   without rendering or writing pages. A miss renders and writes
//!   write-if-changed through `Manual::Write` and records the tree digest.
//!   `--DryRun` and `--Check` always render and report without consulting or
//!   writing the cache.
//!
//! ## Limits
//!
//! - Builds the catalog before probing; the catalog build is the owner of the
//!   input identity, not duplicated here.
//! - Cache I/O never fails the command.

use std::path::Path;

use crate::Manual::{Catalog::Fn as Build_Catalog, Write::Fn as Write};

/// Build the catalog, render every page and icon set, and write or check the
/// generated manual.
///
/// # Errors
///
/// Returns an error when the catalog, a page, the JSON index, an icon set or an
/// output file cannot be produced.
pub fn Fn(LandRoot:&Path, DryRun:bool, Check:bool) -> Result<bool, String> {
	let ((Outcome, Cache, Why, Input_Digest, Output_Digest), Measured) =
		Hosted::Stage::Measure(|| {
			let Catalog = match Build_Catalog(LandRoot) {
				Ok(Catalog) => Catalog,

				Err(Why) => {
					return (
						Err(Why),
						Hosted::Stage::Cache_Status::Uncached,
						Hosted::Stage::Why_Rebuilt::Unknown,
						None,
						None,
					);
				},
			};

			let Catalog_JSON = match crate::Manual::JSON::Fn(&Catalog) {
				Ok(Text) => Text,

				Err(Why) => {
					return (
						Err(Why),
						Hosted::Stage::Cache_Status::Uncached,
						Hosted::Stage::Why_Rebuilt::Unknown,
						None,
						None,
					);
				},
			};

			let Input_Digest = Hosted::Stage::Digest_Text(&Catalog_JSON);

			if DryRun || Check {
				let Outcome = Write(LandRoot, &Catalog, DryRun, Check);

				let (Cache, Why) = match &Outcome {
					Ok(true) => (
						Hosted::Stage::Cache_Status::Uncached,
						Hosted::Stage::Why_Rebuilt::Output_Changed,
					),

					Ok(false) => (
						Hosted::Stage::Cache_Status::Uncached,
						Hosted::Stage::Why_Rebuilt::Current,
					),

					Err(_) => (
						Hosted::Stage::Cache_Status::Uncached,
						Hosted::Stage::Why_Rebuilt::Unknown,
					),
				};

				return (Outcome, Cache, Why, Some(Input_Digest), None);
			}

			let Identity = Hosted::Stage::Cache::Identity::New(
				"maintain-manual",
				"render",
				concat!("Maintain.Manual@", env!("CARGO_PKG_VERSION")),
			)
			.With_Input(&Input_Digest)
			.With_Configuration(
				&crate::Provenance::Digest::Configuration_Digest(&[
					("stage", "maintain-manual"),
					("root", crate::Manual::Paths::Root),
				]),
			);

			let Manager = Hosted::Stage::Cache::Manager_Of(LandRoot);

			let Decision = Hosted::Stage::Cache::Probe(
				&Manager,
				&Identity,
				|Outputs| {
					crate::Provenance::Digest::Declared_Outputs_Current(
						LandRoot, Outputs,
					)
				},
			);

			if let Hosted::Stage::Cache::Probe::Hit(Marker) = &Decision {
				return (
					Ok(false),
					Hosted::Stage::Cache_Status::Hit,
					Hosted::Stage::Why_Rebuilt::Current,
					Some(Input_Digest),
					Some(Marker.Output_Digest.clone()),
				);
			}

			let (Cache, Why) = (Decision.Cache(), Decision.Why());

			let Outcome = Write(LandRoot, &Catalog, DryRun, Check);

			let mut Output_Digest = None;

			if Outcome.is_ok() {
				let Outputs = crate::Provenance::Digest::Declared_Outputs(
					LandRoot,
					&[crate::Manual::Paths::Root],
				);

				let Parts:Vec<String> = Outputs
					.iter()
					.map(|Each| format!("{}\t{}", Each.At, Each.Digest))
					.collect();

				let Refs:Vec<&str> =
					Parts.iter().map(String::as_str).collect();

				let Digest = Hosted::Stage::Digest_Parts(&Refs);

				let Marker = Hosted::Stage::Cache::Marker::New(
					"Maintain.Manual",
					&Identity,
					&Digest,
					Outputs,
				);

				let _ =
					Hosted::Stage::Cache::Record(&Manager, &Identity, &Marker);

				Output_Digest = Some(Digest);
			}

			(Outcome, Cache, Why, Some(Input_Digest), Output_Digest)
		});

	let Detail = match &Outcome {
		Ok(Changed) => {
			let mut Detail = Hosted::Stage::Detail::New(Cache, Why)
				.With_Changed(*Changed);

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

	crate::Stage::Record(
		"Maintain.Manual",
		"Element/Maintain/Configuration/Source/Manual/Run.rs",
		Measured,
		Detail,
	);

	Outcome
}
