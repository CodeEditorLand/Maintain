//! # Gate::Derivation: gate rows for the shared derivation registry and its consumers
//!
//! ## Contract
//!
//! - `Fn() -> Vec<Outcome::Struct>`: runs every `Registry::Derivation_Gates()`
//!   row in registry order and returns one named outcome per check. Rows that
//!   declare `Needs_Root` resolve the Land root once through
//!   `Runtime::Root::Fn::Fn`; a root failure pushes `DerivationRoot` and stops.
//!   The registry rows are:
//!   - `DerivationCatalogCheck`: `Derivation::Catalog::Validate()` — registry
//!     structural and cross-table checks (domain ids/versions, ledger columns,
//!     policies vs outputs, codegen verb links/order, gate resolution, behavior
//!     domain id/version agreement).
//!   - `DerivationLedgerCheck`: `Derivation::Catalog::Ledger_Findings(Root)` —
//!     every published `DerivedGenerationRegistry` row equals the typed
//!     `Registry` tables, no row is missing, duplicated or unexpected, and
//!     every non-row section matches.
//!   - `FeatureMatrixCheck`: `FeatureMatrix::Derive::Fn` succeeds and every
//!     structural invariant holds (`Matrix::Ok`).
//!   - `FeatureCoreCheck`: `FeatureCore::Validate::Check` reports no non-Ok
//!     invariant.
//!   - `KnowledgeDCEGate`: `KnowledgeDCE::Run::Fn` with `Write:false` reports
//!     `Ok`, every structural invariant holds and `KnowledgeDCE::Check::Fn`
//!     confirms the committed Plan/Certificate/State/RouteDispatch texts are
//!     fresh.
//!   - `ServiceGraphGate`: `ServiceGraph::Validate::Fn` reports no `error`
//!     finding.
//!   - `ConformanceGate`: the recorded Reactor conformance rows and their
//!     checked-in canonical certificate match a fresh derivation.
//!   - `FeatureConformanceGate`: `FeatureConformance::Gate::Check` derives the
//!     feature x strategy x flavor matrix and checks invariants/freshness.
//!   - `ReactorDescriptorsCheck`: the descriptor metadata derivation reports no
//!     `Problems` row.
//!   - `TestBuildContractCheck`: the static test-build contract derivation
//!     reports no `Problems` row.
//!   - `LanguageAssociationsGate`: `LanguageAssociations::Gate::Check`.
//!   - `AssetTablesGate`: `AssetTables::Gate::Check`.
//!   - `CommandWireCheck`: `CommandWire::Gate::Check`.
//!   - `DecisionPolicyCheck`: `DecisionPolicy::Gate::Check`.
//!   - `StateAuthorityCheck`: `StateAuthority::Check`.
//!   - `BuildIntegralityCheck`: `Build::Driver::Integrality::Fn` proves the
//!     normal build graph reaches every registered producer, domain, gate and
//!     validator.
//!   - `ValidationHarnessCheck`: the whole `Validate::Registry::All` registry
//!     runs through `Validate::Run_Gated` with default options and fails only
//!     on `Error` rows.
//! - `MUST` return one named outcome per registry row and never stop at the
//!   first failure (mechanism: every row is pushed before `Fn` returns).
//! - `MUST NOT` write: every row is a read-only derivation or validation run.
//!
//! ## Limits
//!
//! - Reads the whole repository through the underlying derivations, so these
//!   rows are the slow part of `Maintain Gate`; they are not run by unit tests
//!   that only need the catalog (see `Test/Derivation/Static.rs`).
//! - `ValidationHarnessCheck` does not pass `--Strict`.
//!
//! Because: a derivation with no gate is an orphan;
//! `Registry::Derivation_Gates` is the one table connecting the registry, the
//! typed domains and the gate harness.

/// Build the derivation-integration gate outcomes from
/// `Registry::Derivation_Gates`.
pub fn Fn() -> Vec<crate::Gate::Outcome::Struct> {
	let mut Out:Vec<crate::Gate::Outcome::Struct> = Vec::new();

	let mut Root:Option<std::path::PathBuf> = None;

	for Each in crate::Registry::Derivation_Gates() {
		if !Each.Needs_Root {
			Out.push(crate::Gate::Outcome::Struct::New(
				Each.Name,
				(Each.Run)(std::path::Path::new("")),
			));

			continue;
		}

		if Root.is_none() {
			match crate::Runtime::Root::Fn::Fn() {
				Ok(At) => Root = Some(At),

				Err(Why) => {
					Out.push(crate::Gate::Outcome::Struct::New(
						"DerivationRoot",
						Err(Why.to_string()),
					));

					return Out;
				},
			}
		}

		Out.push(crate::Gate::Outcome::Struct::New(
			Each.Name,
			(Each.Run)(
				Root.as_deref().unwrap_or_else(|| std::path::Path::new("")),
			),
		));
	}

	Out
}

/// `Derivation::Catalog::Validate`: structural and cross-table validity of the
/// registry.
pub(crate) fn Catalog_Check(_Root:&std::path::Path) -> Result<(), String> {
	let Findings = crate::Derivation::Catalog::Validate();

	if Findings.is_empty() {
		return Ok(());
	}

	Err(Summarize("catalog", {
		let Eliminated:Vec<String> = Findings
			.iter()
			.map(|Each| {
				format!("{} [{}] {}", Each.Domain, Each.Code, Each.Message)
			})
			.collect();

		Eliminated
	}))
}

/// `Catalog::Ledger_Findings`: the generation ledger mirrors the registry
/// exactly.
pub(crate) fn Ledger_Check(Root:&std::path::Path) -> Result<(), String> {
	let Findings = crate::Derivation::Catalog::Ledger_Findings(Root);

	if Findings.is_empty() {
		return Ok(());
	}

	Err(Summarize("derivation ledger", {
		let Eliminated:Vec<String> = Findings
			.iter()
			.map(|Each| {
				format!("{} [{}] {}", Each.Domain, Each.Code, Each.Message)
			})
			.collect();

		Eliminated
	}))
}

/// `Maintain.FeatureConformance`: the generated feature x strategy x flavor
/// conformance matrix is fresh and every structural invariant holds.
pub(crate) fn Feature_Conformance_Gate(
	Root:&std::path::Path,
) -> Result<(), String> {
	crate::FeatureConformance::Gate::Check(Root)
}

/// `Maintain.ReactorDescriptors`: derive the descriptor inventory and fail on
/// any reported problem (the domain emits no artifact).
pub(crate) fn Reactor_Descriptors_Check(
	Root:&std::path::Path,
) -> Result<(), String> {
	let Machine = Hosted::Derivation::Machine::New();

	let Outcome = Machine
		.Derive::<crate::Derivation::ReactorDescriptors::Domain>(
			&crate::Derivation::ReactorDescriptors::Input::New(
				Root.to_path_buf(),
			),
		)
		.map_err(|Why| Why.to_string())?;

	if Outcome.Value.Problems.is_empty() {
		return Ok(());
	}

	Err(Summarize("reactor descriptors", Outcome.Value.Problems))
}

/// `Maintain.TestBuildContract`: derive the authored test-build contract and
/// fail on any reported problem.
pub(crate) fn Test_Build_Contract_Check(
	Root:&std::path::Path,
) -> Result<(), String> {
	let Machine = Hosted::Derivation::Machine::New();

	let Outcome = Machine
		.Derive::<crate::Derivation::TestBuild::Domain>(
			&crate::Derivation::TestBuild::Input { Root:Root.to_path_buf() },
		)
		.map_err(|Why| Why.to_string())?;

	if Outcome.Value.Problems.is_empty() {
		return Ok(());
	}

	Err(Summarize("test-build contract", Outcome.Value.Problems))
}

/// `FeatureMatrix::Derive::Fn`: every structural invariant holds.
pub(crate) fn Feature_Matrix_Check(
	Root:&std::path::Path,
) -> Result<(), String> {
	let Matrix = crate::FeatureMatrix::Derive::Fn(Root)?;

	if Matrix.Ok() {
		return Ok(());
	}

	Err(Summarize("feature matrix invariants", {
		let Eliminated:Vec<String> = Matrix
			.Invariants
			.iter()
			.filter(|Each| !Each.Ok)
			.map(|Each| format!("{}: {}", Each.ID, Each.Detail))
			.collect();

		Eliminated
	}))
}

/// `FeatureCore::Validate::Check`: derive the unified feature core and fail on
/// every non-Ok invariant.
pub(crate) fn Feature_Core_Check(Root:&std::path::Path) -> Result<(), String> {
	let Problems = crate::FeatureCore::Validate::Check(Root)?;

	if Problems.is_empty() {
		return Ok(());
	}

	Err(Summarize("feature core invariants", Problems))
}

/// `KnowledgeDCE::Run::Fn` (read-only) + `KnowledgeDCE::Check::Fn`: fresh and
/// every invariant holds.
pub(crate) fn Knowledge_DCE_Gate(Root:&std::path::Path) -> Result<(), String> {
	let Outcome = crate::KnowledgeDCE::Run::Fn(
		Root,
		&crate::KnowledgeDCE::Run::Options { Write:false, Services:true },
	)?;

	let Freshness = crate::KnowledgeDCE::Check::Fn(Root, &Outcome);

	let mut Problems:Vec<String> = Vec::new();

	if !Outcome.Ok {
		Problems.push(String::from("run outcome is not Ok"));
	}

	for Each in &Outcome.Invariants {
		if !Each.Ok {
			Problems.push(format!("invariant {}: {}", Each.ID, Each.Detail));
		}
	}

	if !Freshness.Fresh {
		for Each in &Freshness.Problems {
			Problems.push(format!("stale: {Each}"));
		}
	}

	if Problems.is_empty() {
		return Ok(());
	}

	Err(Summarize("knowledge-dce", Problems))
}

/// `ServiceGraph::Validate::Fn`: no error-severity finding.
pub(crate) fn Service_Graph_Gate(Root:&std::path::Path) -> Result<(), String> {
	let Result = crate::ServiceGraph::Validate::Fn(
		Root,
		&crate::ServiceGraph::Options::Struct::default(),
	)?;

	let Errors:Vec<String> = Result
		.Findings
		.iter()
		.filter(|Each| Each.severity == "error")
		.map(|Each| format!("{}: {}", Each.id, Each.message))
		.collect();

	if Errors.is_empty() {
		return Ok(());
	}

	Err(Summarize("service graph", Errors))
}

/// `Maintain.Conformance`: the recorded conformance rows are
/// internally consistent and their checked-in canonical certificate matches a
/// fresh derivation. Recorded verdicts are attested, never re-executed.
pub(crate) fn Conformance_Gate(Root:&std::path::Path) -> Result<(), String> {
	let Machine = Hosted::Derivation::Machine::New();

	let Input =
		crate::Derivation::Conformance::Input { Root:Root.to_path_buf() };

	let Derived = Machine
		.Derive::<crate::Derivation::Conformance::Domain>(&Input)
		.map_err(|Why| Why.to_string())?;

	let mut Problems:Vec<String> = Derived.Value.Problems.clone();

	let Checked = Machine
		.Check::<crate::Derivation::Conformance::Domain>(&Input)
		.map_err(|Why| Why.to_string())?;

	for Each in Checked {
		if Each.Changed {
			Problems.push(format!(
				"stale or missing certificate {}: regenerate with `{}`",
				Each.Path.display(),
				crate::Derivation::Conformance::Regen_Command
			));
		}
	}

	if Problems.is_empty() {
		return Ok(());
	}

	Err(Summarize("conformance", Problems))
}

/// `Validate::Run_Gated`: the whole validator registry, failing only on
/// `Error` rows. Defaults to the synchronous `Validate::Run`; the opt-in
/// `Validate::Proactor` owns the jobs when `Reactor` + `LAND_REACTOR_VALIDATE`
/// are enabled.
pub(crate) fn Validation_Harness_Check(
	_Root:&std::path::Path,
) -> Result<(), String> {
	let Options = crate::Validate::Options::Struct::default();

	let Report = crate::Validate::Run_Gated(&Options);

	let Errors:Vec<String> = Report
		.Results
		.iter()
		.filter(|Each| Each.Level == crate::Validate::Report::Level::Error)
		.map(|Each| format!("{}: {}", Each.Check, Each.Detail))
		.collect();

	if Errors.is_empty() {
		return Ok(());
	}

	Err(Summarize("validate", Errors))
}

/// Join at most eight problems, each bounded, so a gate detail stays one line.
fn Summarize(Label:&str, Items:Vec<String>) -> String {
	let Total = Items.len();

	let Shown:Vec<String> = Items
		.into_iter()
		.take(8)
		.map(|Each| {
			let Clean = Each.replace(['\r', '\n'], " ");

			match Clean.char_indices().nth(240) {
				Some((Index, _)) => format!("{}…", &Clean[..Index]),

				None => Clean,
			}
		})
		.collect();

	format!("{Label}: {Total} problem(s): {}", Shown.join("; "))
}
