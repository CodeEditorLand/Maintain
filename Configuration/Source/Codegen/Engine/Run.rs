//! # Codegen::Engine::Run: the `Codegen` verb, one generator over the tree
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, Operation:Registry::Codegen::Table::VerbTable::Enum, DryRun:bool) -> Type<bool>`:
//!   dispatch one codegen operation to the `Run` pointer of its
//!   `Registry::Codegen::Verbs::Fn` row and return whether any artefact
//!   changed.
//! - Every registered generator operation is wrapped by the shared
//!   content-addressed stage cache (`Hosted::Stage::Cache`): the key is the
//!   generator's declared inputs digested through `Provenance::Digest`, the
//!   generator identity and version, and the relevant configuration (`DryRun`,
//!   schema and the `LAND_*`/`LandBuild*` environment). A hit requires the key
//!   to match and every recorded declared output to still exist with its
//!   recorded digest; the operation then returns `Ok(false)` without running
//!   the generator. On a write path a recorded marker whose plain-file,
//!   file-section (`file#Selector`), directory or `Target/Knowledge.redb#...`
//!   section outputs are missing or altered restores them from the shared
//!   cache's verified content-addressed objects (sections through
//!   `Provenance::Digest::Section::Restore_Stage::Fn`, which decodes, replaces and
//!   re-verifies the typed derived kind) before re-checking; `DryRun` never
//!   restores or writes. A miss runs the generator (which writes
//!   write-if-changed) and records the declared outputs and their objects
//!   (sections through `Provenance::Digest::Section::Read_Stage::Fn`) unless
//!   `DryRun` is set. The configuration identity includes the declared output
//!   list digest, so removing or adding a declared output misses and re-runs
//!   the verb. On a successful miss, plain-file outputs recorded by the
//!   previous marker of the verb slot that the current declaration no longer
//!   lists are deleted through the one generation-effect interpreter
//!   (`Emit::Apply::Fn` with `Delete`); a dry run reports them without
//!   deleting. Cache outcomes are reported through `Hosted::Stage::Detail`.
//! - `MUST` cover every `Registry::Codegen::Table::VerbTable::Enum` variant (mechanism:
//!   `Registry::Drift::Validate::Fn()` reports `UnregisteredCodegenVariant` and
//!   `Test/Derivation/Registration.rs` fails when the enum and registry sets
//!   differ).
//! - `MUST` forward `DryRun` to every generator that takes it; `Reconcile`
//!   takes no flag (mechanism: the per-row `Codegen::Run::<Verb>::Fn` dispatch
//!   leaves in `Registry/Codegen/Run.rs`).
//! - Refuses an operation with no registry row as `Enum::Refused`.
//!
//! ## Limits
//!
//! - Does not resolve the Land root; the caller resolves it.
//! - Does not enforce `DryRun` itself; each registry row's dispatch wrapper
//!   decides with it.
//! - Stale plain-file outputs are identified from the previous recorded marker
//!   of the verb slot; a cold or cleared cache cannot name orphans from older
//!   runs, section/virtual rows are never deleted, and directory outputs are
//!   pruned by their owning generator (`CodegenOutput::Output::Prune`).
//! - Does not spawn programs; the generator modules reach `Runtime::Command`.
//!
//! Because: the registry row owns the spelling, help text, build order,
//! ledger id and dispatch target, so a new generator cannot be parsed and
//! silently ignored or dispatched to a different owner than the ledger names.

/// Run one code-generation operation over the tree.
///
/// Returns whether any artefact would have changed, as a **value**. `--Check`
/// is the caller that reads it; a plain run ignores it. The answer must not be
/// a process-global: two generators in one process would reset each other's
/// flag.
///
/// # Errors
///
/// Returns the selected generator's error when it cannot read, render or
/// write its artefact, or `Enum::Refused` when the operation has no
/// `Registry::Codegen::Verbs::Fn` row.
pub fn Fn(
	LandRoot: &Path,

	Operation: Enum,

	DryRun: bool,
) -> ErrorResultType<bool> {
	let ((Outcome, Cache, Why, Input_Digest, Output_Digest), Measured) =
		Hosted::Stage::Measure(|| {
			let Some(Row) = crate::Registry::Codegen::Find::Fn(Operation)
			else {
				return (
					Err(RuntimeErrorEnum::Refused(format!(
						"codegen operation `{Operation:?}` is not registered \
						 in Registry::Codegen::Verbs::Fn"
					))),
					Hosted::Stage::Cache_Status::Uncached,
					Hosted::Stage::Why_Rebuilt::Always_Run,
					None,
					None,
				);
			};

			let Generator =
				::GeneratorRegistry::Generator::Generators::Fn().iter().find(|Each| {
					Each.ID == crate::Registry::Codegen::Ledger_ID::Fn(Row)
				});

			let Some(Generator) = Generator else {
				let Outcome = (Row.Run)(LandRoot, DryRun);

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

				return (Outcome, Cache, Why, None, None);
			};

			let Input_Digest =
				::Generator::Provenance::Digest::Declared::Inputs_Digest::Fn(
					LandRoot,
					Generator.Inputs,
				);

			let Output_Refs: Vec<&str> =
				Generator.Outputs.iter().copied().collect();

			let Outputs_Digest = Hosted::Digest::Parts::Fn(&Output_Refs);

			let Configuration =
				::Generator::Provenance::Digest::Configuration::Configuration_Digest::Fn(&[
					("stage", "maintain-codegen"),
					("operation", Row.Name),
					("schema", Generator.Schema),
					("dry-run", if DryRun { "true" } else { "false" }),
					("outputs", Outputs_Digest.as_str()),
				]);

			let Identity = Hosted::Stage::Cache::Identity::New(
				"maintain-codegen",
				Row.Name,
				&format!("{}@{}", Generator.ID, Generator.Version),
			)
			.With_Input(&Input_Digest)
			.With_Configuration(&Configuration);

			let Manager = Hosted::Stage::Cache::Manager_Of(LandRoot);

			let Probe = match DryRun {
				true => {
					Hosted::Stage::Cache::Probe(
						&Manager,
						&Identity,
						|Outputs| {
							::Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
							LandRoot, Outputs,
						)
						},
					)
				},

				false => {
					Hosted::Stage::Cache::Probe_Restore_With(
						&Manager,
						LandRoot,
						&Identity,
						|Outputs| {
							::Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
							LandRoot, Outputs,
						)
						},
						|Output, Bytes| {
							::Generator::Provenance::Digest::Section::Restore_Stage::Fn(
							LandRoot, Output, Bytes,
						)
						},
					)
				},
			};

			match Probe {
				Hosted::Stage::Cache::Probe::Hit(Marker) => {
					(
						Ok(false),
						Hosted::Stage::Cache_Status::Hit,
						Hosted::Stage::Why_Rebuilt::Current,
						Some(Input_Digest),
						Some(Marker.Output_Digest),
					)
				},

				Hosted::Stage::Cache::Probe::Miss { Cache, Why } => {
					let Previous =
						Hosted::Stage::Cache::Previous(&Manager, &Identity);

					let Outcome = match (Row.Run)(LandRoot, DryRun) {
						Ok(Changed) => {
							Remove_Stale(LandRoot, Previous, DryRun)
								.map(|Removed| Changed || Removed)
						},

						Err(Why) => Err(Why),
					};

					let mut Output_Digest = None;

					if Outcome.is_ok() && !DryRun {
						let Outputs =
							::Generator::Provenance::Digest::Declared::Outputs::Fn(
								LandRoot,
								Generator.Outputs,
							);

						let Digest =
							Hosted::Stage::Cache::Digest_Outputs(&Outputs);

						let Marker = Hosted::Stage::Cache::Marker::New(
							&format!("Codegen.{}", Row.Name),
							&Identity,
							&Digest,
							Outputs,
						);

						let _ = Hosted::Stage::Cache::Record_With(
							&Manager,
							LandRoot,
							&Identity,
							&Marker,
							|Output| {
								::Generator::Provenance::Digest::Section::Read_Stage::Fn(
									LandRoot, Output,
								)
							},
						);

						Output_Digest = Some(Digest);
					}

					(Outcome, Cache, Why, Some(Input_Digest), Output_Digest)
				},
			}
		});

	let Detail = match &Outcome {
		Ok(Changed) => {
			Hosted::Stage::Detail::New(Cache, Why).With_Changed(*Changed)
		},

		Err(_) => {
			Hosted::Stage::Detail::New(
				Cache,
				Hosted::Stage::Why_Rebuilt::Unknown,
			)
			.With_Success(false)
		},
	};

	let Detail = match (Input_Digest, Output_Digest) {
		(Some(Input), Some(Output)) => {
			Detail.With_Input(Input).With_Output(Output)
		},

		(Some(Input), None) => Detail.With_Input(Input),

		(None, Some(Output)) => Detail.With_Output(Output),

		(None, None) => Detail,
	};

	::Generator::Stage::Record(
		&format!("Codegen.{Operation:?}"),
		"Element/Maintain/Configuration/Source/Codegen/Engine/Run.rs",
		Measured,
		Detail,
	);

	Outcome
}

/// Delete plain-file outputs recorded by the previous marker that the current
/// declaration no longer lists, through the one generation-effect interpreter.
/// A dry run reports whether a stale file exists without deleting it; section
/// and virtual rows and files still covered by a current declaration are left
/// untouched.
fn Remove_Stale(
	LandRoot: &Path,

	Previous: Option<Hosted::Stage::Cache::Marker>,

	DryRun: bool,
) -> ErrorResultType<bool> {
	let Some(Previous) = Previous else {
		return Ok(false);
	};

	let mut Changed = false;

	for Old in &Previous.Outputs {
		if Old.At.contains('#') {
			continue;
		}

		let Relative = Hosted::Path::Slash::Fn(Old.At.trim_end_matches('/'));

		if Declared_Output(&Relative) {
			continue;
		}

		let Some(At) = Hosted::Stage::Cache::Output_Path(LandRoot, &Old.At)
		else {
			continue;
		};

		if At.is_dir() {
			continue;
		}

		let Effect =
			Effect::GenerationEffect::Delete { Path: At.display().to_string() };

		let Outcome = ::Generator::Codegen::Engine::Emit::Apply::Fn(
			&Effect, DryRun, None,
		)
		.map_err(|Why| {
			RuntimeErrorEnum::Manifest(format!(
				"stale output `{}`: {Why}",
				Old.At
			))
		})?;

		Changed |= Outcome.Changed;
	}

	Ok(Changed)
}

/// Whether any current generator or derivation declaration still names
/// `Relative` (or a directory containing it); a stale output claimed by another
/// owner is never deleted.
fn Declared_Output(Relative: &str) -> bool {
	let Matches = |Raw: &str| {
		let File = Raw.split('#').next().unwrap_or(Raw).trim();

		let Cleaned = Hosted::Path::Slash::Fn(File.trim_end_matches('/'));

		Cleaned == Relative
			|| Relative.starts_with(format!("{Cleaned}/").as_str())
	};

	let Generators = ::GeneratorRegistry::Generator::Generators::Fn();

	if Generators
		.iter()
		.any(|Each| Each.Outputs.iter().any(|Declared| Matches(*Declared)))
	{
		return true;
	}

	let Derivations = ::GeneratorRegistry::Derivation::Derivations::Fn();

	if Derivations.iter().any(|Each| {
		Each.Ledger.Outputs.iter().any(|Declared| Matches(*Declared))
	}) {
		return true;
	}

	let Others = ::GeneratorRegistry::Artifact::Other_Artifacts::Fn();

	Others.iter().any(|Each| {
		Each.Ledger.Outputs.iter().any(|Declared| Matches(*Declared))
	})
}

use std::path::Path;

use Store::Build::Generation::Effect;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::Registry::Codegen::Table::VerbTable::Enum;
