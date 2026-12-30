//! # Manual::Run: the `Maintain Manual` command
//!
//! ## Contract
//!
//! - `Fn(LandRoot, DryRun, Check) -> Result<bool, String>`: build the catalog,
//!   render every page and icon set, and write or check the generated manual;
//!   returns whether anything changed.
//! - The writing run (`!DryRun && !Check`) is wrapped by the shared
//!   content-addressed stage cache: the input digest covers the rendered
//!   catalog JSON digest and the authored template map (the catalog projects
//!   the route tables, profiles, configuration, pairings, templates and icon
//!   recipes plus the Registry/Ownership/WorkspaceTopology/Dependency metadata
//!   digest), the generator is `Maintain.Manual@2` (`Generator`, the semantic
//!   stage version bumped only when manual rendering semantics change, never on
//!   a package-version bump) and the configuration is the stage id and manual
//!   root. Whole-tree and per-page/icon cache decisions publish into
//!   `Performance::Metrics::Documentation`. A hit requires the recorded `Documentation/Manual` tree digest to
//!   match the current tree; the command then returns `Ok(false)` without
//!   rendering or writing pages. On a write-path miss the recorded directory
//!   output is restored from its verified content-addressed tree manifest and
//!   child file objects (`Probe_Restore`, re-checking the full
//!   `Hosted::Digest::Tree::Directory` digest) before the command returns
//!   `Ok(false)` on the restored hit; a missing or corrupt object or a stale
//!   extra file misses; `Manual::Write` then consults one per-page (and
//!   per-icon) semantic-digest slot, renders and writes only the pages whose
//!   recorded output is absent or changed through `Hosted::File::WriteChanged`,
//!   and the run records the tree digest and its manifest/child objects through
//!   `Record`. `--DryRun` and `--Check` always render and report without
//!   consulting or writing the cache.
//!
//! ## Limits
//!
//! - Builds the catalog before probing; the catalog build is the owner of the
//!   input identity, not duplicated here.
//! - Cache I/O never fails the command.

/// Semantic generator identity of the manual stage; bump when the rendered
/// manual pages, page index or icon set semantics change (never on an
/// unrelated package-version bump).
pub const Generator:&str = "Maintain.Manual@2";

use std::path::Path;

use crate::Manual::{Catalog::Fn as Build_Catalog, Write::Fn as Write};
use crate::Performance::Metrics::Documentation::{
	Kind as Documentation_Kind, Record as Record_Documentation,
};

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

			let Input_Digest = match crate::Manual::Pages::Input_Digest(
				&Catalog,
				&Catalog_JSON,
			) {
				Ok(Digest) => Digest,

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

			if DryRun || Check {
				let Outcome =
					Write(LandRoot, &Catalog, &Catalog_JSON, DryRun, Check);

				let (Cache, Why) = match &Outcome {
					Ok(true) => {
						(
							Hosted::Stage::Cache_Status::Uncached,
							Hosted::Stage::Why_Rebuilt::Output_Changed,
						)
					},

					Ok(false) => {
						(
							Hosted::Stage::Cache_Status::Uncached,
							Hosted::Stage::Why_Rebuilt::Current,
						)
					},

					Err(_) => {
						(
							Hosted::Stage::Cache_Status::Uncached,
							Hosted::Stage::Why_Rebuilt::Unknown,
						)
					},
				};

				Record_Documentation(
					Documentation_Kind::Manual_Tree,
					Cache,
					Why,
					Outcome.as_ref().copied().unwrap_or(false),
				);

				return (Outcome, Cache, Why, Some(Input_Digest), None);
			}

			let Identity = Hosted::Stage::Cache::Identity::New(
				"maintain-manual",
				"render",
				Generator,
			)
			.With_Input(&Input_Digest)
			.With_Configuration(
				&::Generator::Provenance::Digest::Configuration_Digest(&[
					("stage", "maintain-manual"),
					("root", crate::Manual::Paths::Root),
				]),
			);

			let Manager = Hosted::Stage::Cache::Manager_Of(LandRoot);

			let Decision = Hosted::Stage::Cache::Probe_Restore(
				&Manager,
				LandRoot,
				&Identity,
				|Outputs| {
					::Generator::Provenance::Digest::Declared_Outputs_Current(
						LandRoot, Outputs,
					)
				},
			);

			if let Hosted::Stage::Cache::Probe::Hit(Marker) = &Decision {
				Record_Documentation(
					Documentation_Kind::Manual_Tree,
					Hosted::Stage::Cache_Status::Hit,
					Hosted::Stage::Why_Rebuilt::Current,
					false,
				);

				crate::Performance::Metrics::Documentation::Record_Reused_Pages(
					crate::Manual::Pages::Page_Count(&Catalog),
				);

				crate::Performance::Metrics::Documentation::Record_Reused_Icons(
					Catalog.Icons.len() as u64,
				);

				return (
					Ok(false),
					Hosted::Stage::Cache_Status::Hit,
					Hosted::Stage::Why_Rebuilt::Current,
					Some(Input_Digest),
					Some(Marker.Output_Digest.clone()),
				);
			}

			let (Cache, Why) = (Decision.Cache(), Decision.Why());

			let Outcome =
				Write(LandRoot, &Catalog, &Catalog_JSON, DryRun, Check);

			let mut Output_Digest = None;

			if Outcome.is_ok() {
				let Outputs = ::Generator::Provenance::Digest::Declared_Outputs(
					LandRoot,
					&[crate::Manual::Paths::Root],
				);

				let Digest = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

				let Marker = Hosted::Stage::Cache::Marker::New(
					"Maintain.Manual",
					&Identity,
					&Digest,
					Outputs,
				);

				let _ = Hosted::Stage::Cache::Record(
					&Manager, LandRoot, &Identity, &Marker,
				);

				Output_Digest = Some(Digest);
			}

			Record_Documentation(
				Documentation_Kind::Manual_Tree,
				Cache,
				Why,
				Outcome.as_ref().copied().unwrap_or(false),
			);

			(Outcome, Cache, Why, Some(Input_Digest), Output_Digest)
		});

	let Detail = match &Outcome {
		Ok(Changed) => {
			let mut Detail =
				Hosted::Stage::Detail::New(Cache, Why).With_Changed(*Changed);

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
		"Maintain.Manual",
		"Element/Maintain/Configuration/Source/Manual/Run.rs",
		Measured,
		Detail,
	);

	Outcome
}
