//! # Gate::Derivation: gate rows for the shared derivation catalog and its consumers
//!
//! ## Contract
//!
//! - `Fn() -> Vec<Outcome::Struct>`: the derivation-integration rows appended
//!   to the shared `Gate::Fn` harness by one `Out.extend(...)` call:
//!   - `DerivationCatalogCheck`: `Derivation::Catalog::Validate()` — every
//!     registered domain has a non-empty id/version/description and a unique
//!     id.
//!   - `DerivationLedgerCheck`: `Derivation::Catalog::Ledger_Findings(Root)` —
//!     every registered domain has exactly one ledger row (`Generators[]` or
//!     `Artifacts[]`) in `Element/Maintain/Model/Generation.json` and every
//!     projected column (producer, source, version, schema, certificate,
//!     inputs, outputs, regen, policy, gate) matches the catalog. A missing,
//!     duplicate or drifted ledger row is reported by domain id and field.
//!   - `FeatureMatrixCheck`: `FeatureMatrix::Derive::Fn` succeeds and every
//!     structural invariant holds (`Matrix::Ok`); non-fatal gaps stay
//!     informational and are not failures here.
//!   - `KnowledgeDCEGate`: `KnowledgeDCE::Run::Fn` with `Write:false` reports
//!     `Ok`, every structural invariant holds and `KnowledgeDCE::Check::Fn`
//!     confirms the committed Plan/Certificate/State/RouteDispatch texts are
//!     fresh.
//!   - `ServiceGraphGate`: `ServiceGraph::Validate::Fn` reports no `error`
//!     finding (warnings stay advisory, matching the `Maintain ServiceGraph`
//!     exit code).
//!   - `ConformanceGate`: `Maintain.Conformance` validates the deterministic
//!     Reactor conformance manifest (shape, counts, exactness semantics) and
//!     confirms the checked-in canonical `Land.Certificate/1` envelope matches
//!     a fresh derivation. It attests recorded verdicts only and never runs a
//!     behavioural suite.
//!   - `ReactorDescriptorsCheck`: `Maintain.ReactorDescriptors` derives the
//!     expected ReactorCommands/ReactorDomainCommands descriptor metadata from
//!     the Common channel table, Store vocabulary and authored row policy and
//!     fails on any `Problems` row (no artifact is emitted).
//!   - `TestBuildContractCheck`: `Maintain.TestBuildContract` statically
//!     validates the authored upstream test-build contract (Rest's staged
//!     harness list against the Sky harness directory, root test-only
//!     devDependency pins and runner scripts, the declarative applicability
//!     overlay, and Maintain/Rest default roots and harness directory) and
//!     fails on any `Problems` row. The canonical certificate is build-only
//!     under `Target/land-test` and is never emitted by the gate.
//!   - `LanguageAssociationsGate`: `LanguageAssociations::Gate::Check` derives
//!     the language-association tables from the contributions fact plus the
//!     supplemental manifest and confirms the committed Rust projection and
//!     canonical certificate are fresh and valid (read-only).
//!   - `AssetTablesGate`: `AssetTables::Gate::Check` derives the static MIME
//!     rows and localized built-in theme rows from the shared MIME table, the
//!     contributions fact and the pinned label tables, and confirms the
//!     committed Rust/TypeScript projections and canonical certificate are
//!     fresh and valid (read-only).
//!   - `DecisionPolicyCheck`: `DecisionPolicy::Gate::Check` derives the
//!     decision policy, rejects unclassified/duplicate/empty-provenance
//!     decisions and stale or missing projections; the regeneration command is
//!     `cargo run -q -p Maintain -- DecisionPolicy`.
//!   - `StateAuthorityCheck`: `StateAuthority::Check` derives the
//!     single-authority state matrix and byte-compares the generated typed
//!     TypeScript projection; the regeneration command is `cargo run -q -p
//!     Maintain -- StateAuthority`.
//!   - `BuildIntegralityCheck`: `Build::Driver::Integrality::Fn` proves the
//!     normal build graph (`Build::Driver::Derive::Fn`) still reaches every
//!     registered Codegen operation, catalog domain emit, gate harness and
//!     Validate registry, and that every Codegen verb is in
//!     `All::Operations::Const` or explicitly classified.
//!   - `CommandWireCheck`: `CommandWire::Gate::Check` derives the typed
//!     command-wire module (`FileCommand`/`DomainCommand` serde wire enums, row
//!     tables and `wire()` dispatch) from the Reactor descriptor rows and the
//!     typed command enum declarations, and confirms the committed Rust
//!     projection and canonical certificate are fresh and valid (read-only).
//!   - `ValidationHarnessCheck`: the whole `Validate::Registry::All` registry
//!     runs through `Validate::Run_Gated` with default options and fails only
//!     on `Error` rows, so every registered validator (derivations, provenance,
//!     Tauri tools, NLS, coverage, …) is reachable from `Maintain Gate` without
//!     listing each one twice. `Run_Gated` is `Validate::Run` unless the opt-in
//!     `Reactor` Cargo feature and `LAND_REACTOR_VALIDATE` route the run
//!     through `Validate::Proactor`.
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
		"DerivationLedgerCheck",
		Ledger_Check(&Root),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"FeatureMatrixCheck",
		Feature_Matrix_Check(&Root),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"FeatureCoreCheck",
		Feature_Core_Check(&Root),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"KnowledgeDCEGate",
		Knowledge_DCE_Gate(&Root),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"ServiceGraphGate",
		Service_Graph_Gate(&Root),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"ConformanceGate",
		Conformance_Gate(&Root),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"FeatureConformanceGate",
		Feature_Conformance_Gate(&Root),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"ReactorDescriptorsCheck",
		Reactor_Descriptors_Check(&Root),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"TestBuildContractCheck",
		Test_Build_Contract_Check(&Root),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"LanguageAssociationsGate",
		crate::LanguageAssociations::Gate::Check(&Root),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"AssetTablesGate",
		crate::AssetTables::Gate::Check(&Root),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"CommandWireCheck",
		crate::CommandWire::Gate::Check(&Root),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"DecisionPolicyCheck",
		crate::DecisionPolicy::Gate::Check(&Root),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"StateAuthorityCheck",
		crate::StateAuthority::Check(&Root),
	));

	Out.push(crate::Gate::Outcome::Struct::New(
		"BuildIntegralityCheck",
		crate::Build::Driver::Integrality::Fn(&Root),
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

/// `Catalog::Ledger_Findings`: the generation ledger's Catalog-owned artifact
/// rows mirror the catalog projection exactly.
fn Ledger_Check(Root:&std::path::Path) -> Result<(), String> {
	let Findings = crate::Derivation::Catalog::Ledger_Findings(Root);

	if Findings.is_empty() {
		return Ok(());
	}

	let Lines:Vec<String> = Findings
		.iter()
		.map(|Each| format!("{} [{}] {}", Each.Domain, Each.Code, Each.Message))
		.collect();

	Err(Summarize("derivation ledger", Lines))
}

/// `Maintain.FeatureConformance`: the generated feature x strategy x flavor
/// conformance matrix is fresh, every structural invariant holds, every
/// unavailable cell carries an accepted omission policy, Legacy/Reactor parity
/// holds for both plans and every flavor, no feature/capability was dropped or
/// downgraded against the accepted baseline, and no fork or orphan Cargo
/// feature exists. Read-only; never writes artifacts or the baseline.
fn Feature_Conformance_Gate(Root:&std::path::Path) -> Result<(), String> {
	crate::FeatureConformance::Gate::Check(Root)
}

/// `Maintain.ReactorDescriptors`: derive the descriptor inventory and fail on
/// any reported problem (the domain emits no artifact).
fn Reactor_Descriptors_Check(Root:&std::path::Path) -> Result<(), String> {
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
/// fail on any reported problem (the domain emits only a build-only
/// certificate, which the gate never writes).
fn Test_Build_Contract_Check(Root:&std::path::Path) -> Result<(), String> {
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
fn Feature_Matrix_Check(Root:&std::path::Path) -> Result<(), String> {
	let Matrix = crate::FeatureMatrix::Derive::Fn(Root)?;

	if Matrix.Ok() {
		return Ok(());
	}

	let Failed:Vec<String> = Matrix
		.Invariants
		.iter()
		.filter(|Each| !Each.Ok)
		.map(|Each| format!("{}: {}", Each.ID, Each.Detail))
		.collect();

	Err(Summarize("feature matrix invariants", Failed))
}

/// `FeatureCore::Validate::Check`: derive the unified feature core and fail on
/// every non-Ok invariant (registry/manifest parity, umbrella membership,
/// 96-profile coverage, non-reactor/reactor parity, capabilities, tier
/// features, conformance hooks).
fn Feature_Core_Check(Root:&std::path::Path) -> Result<(), String> {
	let Problems = crate::FeatureCore::Validate::Check(Root)?;

	if Problems.is_empty() {
		return Ok(());
	}

	Err(Summarize("feature core invariants", Problems))
}

/// `KnowledgeDCE::Run::Fn` (read-only) + `KnowledgeDCE::Check::Fn`: fresh and
/// every invariant holds.
fn Knowledge_DCE_Gate(Root:&std::path::Path) -> Result<(), String> {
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

/// `Maintain.Conformance`: the deterministic conformance manifest is
/// internally consistent and its checked-in canonical certificate matches a
/// fresh derivation. Recorded verdicts are attested, never re-executed.
fn Conformance_Gate(Root:&std::path::Path) -> Result<(), String> {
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
fn Validation_Harness_Check() -> Result<(), String> {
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
