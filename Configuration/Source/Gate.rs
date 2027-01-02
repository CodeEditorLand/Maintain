//! # Gate: re-runnable checks over the shared models
//!
//! ## Contract
//!
//! - `Outcome::Struct`: one named gate result with `Name`, `Passed` and
//!   `Detail`.
//! - `Outcome::New(&str, Result<(), String>) -> Self`: build one outcome;
//!   success sets `Detail` to `"ok"` and failure copies the error text.
//! - `Fn() -> Vec<Outcome>`: run every retained shared-model check
//!   (`Gate::Checks`) and derivation gate (`Registry::Derivation::Gates`) and
//!   return one named outcome per check. `CodegenCheck` owns codegen, template,
//!   Services, Mountain generated Rest and TrackModel freshness;
//!   `StructuralIntegrityCheck` parses every first-party source; the remaining
//!   rows cover fixtures, generation collisions, generated TypeScript validity,
//!   profile matrix, variant coverage, Knowledge DCE and shard provenance.
//! - `MUST` fail a source-derived gate when the fact cannot be derived instead
//!   of reusing committed bytes (mechanism: `Result`).
//! - `Shell::Fn(<LandRoot>) -> Vec<Outcome>`: check the explicit shell
//!   decisions (allowlisted `.sh` names, sh shebang, `sh` package invocations)
//!   and return one named outcome per check.
//! - `MUST` return a named outcome for every check and never stop at the first
//!   failure (mechanism: `Fn` pushes every `Outcome::New` call).
//! - Refuses a hidden failure: a failed check is an `Outcome::Struct` with
//!   `Passed:false` and the error detail (mechanism: `Outcome::New` match).
//!
//! ## Limits
//!
//! - Does not aggregate the outcomes into one pass/fail; the caller decides.
//! - Does not stop on a failing check or re-run it; every check runs once.
//!
//! Because: a spike is closed by a re-runnable gate that prints a receipt
//! instead of prose.

pub mod Shell;

pub mod Outcome;

pub mod Check;

pub mod Generation;

pub mod Checks;

pub mod Derivation;

pub mod Incremental;

pub mod Stage;

pub mod Complete_Inputs;

/// Run every shared-model gate through the content-addressed stage cache.
///
/// The semantic identity is the full-harness input digest
/// (`Gate::Stage::Input_Digest`), the stage configuration (stage, schema and
/// full-gate slot) and the generator identity. A hit returns the recorded
/// outcome rows without running the checks; a miss runs
/// `Gate::Incremental::Run_All` over `Gate::Checks` and the derivation gates
/// and records the outcome rows only when every row passed.
pub fn Fn() -> Vec<crate::Gate::Outcome::GateOutcomeRow> {
	let ((Outcome, Cache, Why, Input_Digest, Output_Digest), Measured) =
		Hosted::Stage::Measure(|| {
			let Ok(Root) = ::Runtime::Root::Fn::Fn() else {
				return (
					crate::Gate::Incremental::Run_All(
						std::path::Path::new(""),
						true,
					),
					Hosted::Stage::Cache_Status::Uncached,
					Hosted::Stage::Why_Rebuilt::Always_Run,
					None,
					None,
				);
			};

			if crate::Validate::Incremental::Bypass_Active() {
				return (
					crate::Gate::Incremental::Run_All(&Root, false),
					Hosted::Stage::Cache_Status::Uncached,
					Hosted::Stage::Why_Rebuilt::Cache_Disabled,
					None,
					None,
				);
			}

			let Input = crate::Gate::Stage::Input_Digest(&Root);

			let Configuration = crate::Gate::Stage::Configuration_Digest(&[
				("stage", "maintain-gate"),
				("schema", crate::Gate::Stage::Schema),
				("gate", "full"),
			]);

			crate::Gate::Stage::Run(
				&Root,
				"gate",
				&Input,
				&Configuration,
				|| crate::Gate::Incremental::Run_All(&Root, true),
			)
		});

	let Passed = Outcome.iter().filter(|Each| Each.Passed).count();

	let Failed = Outcome.len().saturating_sub(Passed);

	let Names: Vec<&str> =
		Outcome.iter().map(|Each| Each.Name.as_str()).collect();

	let Rows: Vec<String> = Outcome
		.iter()
		.map(|Each| format!("{}:{}:{}", Each.Name, Each.Passed, Each.Detail))
		.collect();

	let Row_Refs: Vec<&str> = Rows.iter().map(String::as_str).collect();

	let Input_Digest =
		Input_Digest.unwrap_or_else(|| Hosted::Digest::Parts::Fn(&Names));

	let Output_Digest =
		Output_Digest.unwrap_or_else(|| Hosted::Digest::Parts::Fn(&Row_Refs));

	let Detail = Hosted::Stage::Detail::New(Cache, Why)
		.With_Input(Input_Digest)
		.With_Output(Output_Digest)
		.With_Success(Failed == 0);

	::Generator::Stage::Record(
		"Maintain.Gate",
		"Element/Maintain/Configuration/Source/Gate.rs",
		Measured,
		Detail,
	);

	if let Ok(Root) = ::Runtime::Root::Fn::Fn() {
		// A full-slot cache hit skips Run_Selected_Names; prune the Gate-owned
		// namespaces here so stale/corrupt Gate rows are still collected once.
		// Misses prune inside Run_Selected_Names; bypass/uncached paths skip.
		if matches!(Cache, Hosted::Stage::Cache_Status::Hit)
			&& !crate::Validate::Incremental::Bypass_Active()
		{
			crate::Gate::Incremental::Prune_Owned(&Root);
		}

		let Selection =
			crate::Performance::Metrics::Selection::Counts::Struct::Full_With_Impact(&Root);

		let _ = crate::Performance::Metrics::Emit::Process::With_Bypass(
			&Root,
			Selection,
			None,
			crate::Validate::Incremental::Bypass_Active(),
		);
	}

	Outcome
}
