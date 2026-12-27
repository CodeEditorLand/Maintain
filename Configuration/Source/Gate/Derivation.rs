//! # Gate::Derivation: gate rows for the shared derivation catalog and its consumers
//!
//! ## Contract
//!
//! - `Fn() -> Vec<Outcome::Struct>`: the derivation-integration rows appended
//!   to the shared `Gate::Fn` harness by one `Out.extend(...)` call:
//!   - `DerivationCatalogCheck`: `Derivation::Catalog::Validate()` — every
//!     registered domain has a non-empty id/version/description and a unique
//!     id.
//!   - `FeatureMatrixCheck`: `FeatureMatrix::Derive::Fn` succeeds and every
//!     structural invariant holds (`Matrix::Ok`); non-fatal gaps stay
//!     informational and are not failures here.
//!   - `KnowledgeDceGate`: `KnowledgeDce::Run::Fn` with `Write:false` reports
//!     `Ok`, every structural invariant holds and `KnowledgeDce::Check::Fn`
//!     confirms the committed Plan/Certificate/State/RouteDispatch texts are
//!     fresh.
//!   - `ServiceGraphGate`: `ServiceGraph::Validate::Fn` reports no `error`
//!     finding (warnings stay advisory, matching the `Maintain ServiceGraph`
//!     exit code).
//!   - `ValidationHarnessCheck`: the whole `Validate::Registry::All` registry
//!     runs through `Validate::Run` with default options and fails only on
//!     `Error` rows, so every registered validator (derivations, provenance,
//!     Tauri tools, NLS, coverage, …) is reachable from `Maintain Gate` without
//!     listing each one twice.
//! - `MUST` return one named outcome per check and never stop at the first
//!   failure (mechanism: every row is pushed before `Fn` returns).
//! - `MUST NOT` write: every row is a read-only derivation or validation run;
//!   artifact emission stays with the generators and `Machine::Emit`.
//!
//! ## Limits
//!
//! - Reads the whole repository through the underlying derivations, so these
//!   rows are the slow part of `Maintain Gate`; they are not run by unit tests
//!   that only need the catalog (see `Test/Derivation/Static.rs`).
//! - `ValidationHarnessCheck` does not pass `--Strict`: warnings stay warnings
//!   here; the CLI `Maintain Validate --Strict` remains the strict gate.
//!
//! Because: a derivation with no gate is an orphan; one module owns the rows
//! that connect the catalog, the typed domains and the validator registry to
//! the gate harness.

/// Build the derivation-integration gate outcomes.
pub fn Fn() -> Vec<crate::Gate::Outcome::Struct> {
	let mut Out:Vec<crate::Gate::Outcome::Struct> = Vec::new();

	Out.push(crate::Gate::Outcome::Struct::New(
		"DerivationCatalogCheck",
		Catalog_Check(),
	));

	let Root = match crate::Runtime::Root::Fn::Fn() {
		Ok(Root) => Root,

		Err(Why) => {
			Out.push(crate::Gate::Outcome::Struct::New(
				"DerivationRoot",
				Err(Why.to_string()),
			));

			return Out;
		},
	};

	Out.push(crate::Gate::Outcome::Struct::New(
		"FeatureMatrixCheck",
		Feature_Matrix_Check(&Root),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"KnowledgeDceGate",
		Knowledge_Dce_Gate(&Root),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"ServiceGraphGate",
		Service_Graph_Gate(&Root),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"ValidationHarnessCheck",
		Validation_Harness_Check(),
	));

	Out
}

/// `Derivation::Catalog::Validate`: structural validity of the domain registry.
fn Catalog_Check() -> Result<(), String> {
	let Findings = crate::Derivation::Catalog::Validate();

	if Findings.is_empty() {
		return Ok(());
	}

	let Lines:Vec<String> = Findings
		.iter()
		.map(|Each| format!("{} [{}] {}", Each.Domain, Each.Code, Each.Message))
		.collect();

	Err(Summarize("catalog", Lines))
}

/// `FeatureMatrix::Derive::Fn`: every structural invariant holds.
fn Feature_Matrix_Check(Root:&std::path::Path) -> Result<(), String> {
	let Matrix = crate::FeatureMatrix::Derive::Fn(Root)?;

	if Matrix.Ok() {
		return Ok(());
	}

	let Failed:Vec<String> = Matrix
		.Invariants
		.iter()
		.filter(|Each| !Each.Ok)
		.map(|Each| format!("{}: {}", Each.Id, Each.Detail))
		.collect();

	Err(Summarize("feature matrix invariants", Failed))
}

/// `KnowledgeDce::Run::Fn` (read-only) + `KnowledgeDce::Check::Fn`: fresh and
/// every invariant holds.
fn Knowledge_Dce_Gate(Root:&std::path::Path) -> Result<(), String> {
	let Outcome = crate::KnowledgeDce::Run::Fn(
		Root,
		&crate::KnowledgeDce::Run::Options { Write:false, Services:true },
	)?;

	let Freshness = crate::KnowledgeDce::Check::Fn(Root, &Outcome);

	let mut Problems:Vec<String> = Vec::new();

	if !Outcome.Ok {
		Problems.push(String::from("run outcome is not Ok"));
	}

	for Each in &Outcome.Invariants {
		if !Each.Ok {
			Problems.push(format!("invariant {}: {}", Each.Id, Each.Detail));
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
fn Service_Graph_Gate(Root:&std::path::Path) -> Result<(), String> {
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

/// `Validate::Run`: the whole validator registry, failing only on `Error` rows.
fn Validation_Harness_Check() -> Result<(), String> {
	let Options = crate::Validate::Options::Struct::default();

	let Report = crate::Validate::Run(&Options);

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
