//! # Test::Gate::Gate::Incremental: Gate change-impact selection and bounded checks
//!
//! ## Contract
//!
//! - `GateChecksAreBoundedUniqueAndResolveInputs`: every `Gate::Fn` check is
//!   one `Gate::Checks` row with a unique name, the named gates owned by
//!   `VerificationMatrix::Registry::Gate_Inputs` resolve through that owner,
//!   and every other row declares inputs.
//! - `GateIncrementalSelectsAffectedCheckByChangedFile`: an injected changed
//!   file selects its declared gate check without full fallback.
//! - `GateIncrementalUnchangedRunsNoCheck`: a changed request with no changed
//!   files is `Unchanged` and `Run_With_Plan` returns zero outcomes.
//! - `GateIncrementalSelectsAffectedCheckByAffectedPath`: `--Affected` selects
//!   the bounded checks whose declared inputs name that path.
//! - `GateIncrementalSelectsOwnedGateChecks`: `--Owner Maintain` selects owned
//!   gate checks and validators.
//! - `GateIncrementalSelectsGeneratorGate`: `--Generator` selects the ledger
//!   row's gate (`CodegenCheck`).
//! - `GateIncrementalUnmappedFallsBackToFullPlan`: an unmapped changed file
//!   selects every bounded check and every derivation gate for the uncached
//!   fallback.
//! - `GateIncrementalFullPlanCoversEveryCheck`: the full plan selects every
//!   `Gate::Checks` row and every `Registry::Derivation_Gates` row.
//! - `GateIncrementalRunsSelectedCheckAndReportsUnknownGate`: a selected
//!   bounded check runs and an unknown selected gate yields a failing
//!   `UnknownGate:<name>` outcome.
//! - `GateIncrementalCacheableDerivationGates`: the special derivation gates
//!   whose reads exceed their declared inputs always run; the rest are
//!   cacheable.
//!
//! ## Limits
//!
//! - These tests read the real Land metadata and run only the cheap `Catalogue`
//!   check; they never run the full gate, regenerate, or write the repository.
//!   Cache hit/miss/invalidation behavior on scratch files is covered by
//!   `Test/Validate.rs` through the shared `Validate::Incremental` owner.

use LibraryMaintain::{Gate, Validate::Select};

fn Root() -> std::path::PathBuf { Runtime::Root::Fn::Fn().expect("Land root") }

fn Names(List:&[Select::Selected]) -> Vec<String> {

	List.iter().map(|Each| Each.Name.clone()).collect()
}

#[test]
fn GateChecksAreBoundedUniqueAndResolveInputs() {

	let Checks = Gate::Checks::All();

	assert!(!Checks.is_empty());

	let mut Seen:Vec<&str> = Vec::new();

	for Check in Checks {
		assert!(!Check.Name.is_empty());

		assert!(Check.Description.is_empty() == false);

		assert!(
			!Seen.contains(&Check.Name),

			"duplicate gate check {}",

			Check.Name
		);

		Seen.push(Check.Name);

		assert!(
			!Gate::Checks::Inputs(Check.Name).is_empty(),

			"gate check {} declares no inputs",

			Check.Name
		);
	}

	for Named in ::VerificationMatrix::Registry::Gate_Inputs() {
		assert_eq!(
			Gate::Checks::Inputs(Named.Name),

			Named.Inputs,

			"named gate {} must resolve through Gate_Inputs",

			Named.Name
		);
	}

	for Expected in [
		"Catalogue",

		"CodegenCheck",

		"DTOParity",

		"TemplateCheck",

		"ProfileMatrixCheck",

		"KnowledgeDCEProfileCheck",

		"TypeScriptValidity",

		"VerificationMatrixCheck",
	] {
		assert!(
			Seen.iter().any(|Each| *Each == Expected),

			"missing gate check {Expected}"
		);
	}
}

#[test]
fn GateIncrementalSelectsAffectedCheckByChangedFile() {

	let Request =
		Select::Request { Changed:true, ..Select::Request::default() };

	let Plan = Select::Build_With_Changed(
		&Root(),

		&Request,

		vec![String::from(
			"Element/Maintain/Configuration/Source/Gate/Check/Surface/Template_Check.rs",
		)],
	)
	.expect("impact plan");

	assert_eq!(Plan.Mode, Select::Mode::Selected);

	let Selected = Names(&Plan.Gates);

	assert!(
		Selected.iter().any(|Each| Each == "TemplateCheck"),

		"TemplateCheck must be selected: {Selected:?}"
	);

	assert!(
		Plan.Gates.iter().any(|Each| {
			Each.Name == "TemplateCheck"
				&& Each.Reasons.iter().any(|Reason| {
					Reason.contains("Template_Check.rs")

						&& Reason.contains("declared file input")
				})
		}),

		"selection must explain the changed file: {:?}",

		Plan.Gates
	);

	let Total = Gate::Checks::All().len()

		+ LibraryMaintain::Registry::Derivation_Gates().len();

	assert!(
		Selected.len() < Total,

		"changed file selection must narrow below the full gate"
	);
}

#[test]
fn GateIncrementalUnchangedRunsNoCheck() {

	let Request =
		Select::Request { Changed:true, ..Select::Request::default() };

	let Plan = Select::Build_With_Changed(&Root(), &Request, Vec::new())
		.expect("unchanged plan");

	assert_eq!(Plan.Mode, Select::Mode::Unchanged);

	assert!(Plan.Gates.is_empty());

	assert!(Plan.Validators.is_empty());

	let Outcomes = Gate::Incremental::Run_With_Plan(&Root(), &Plan, true);

	assert!(Outcomes.is_empty());
}

#[test]
fn GateIncrementalSelectsAffectedCheckByAffectedPath() {

	let Request = Select::Request {
		Affected:vec![String::from(
			"Element/Maintain/Configuration/Source/Gate/Checks.rs",
		)],
		..Select::Request::default()
	};

	let Plan = Select::Build(&Root(), &Request).expect("affected plan");

	assert_eq!(Plan.Mode, Select::Mode::Selected);

	let Selected = Names(&Plan.Gates);

	for Expected in ["Catalogue", "AssemblyDeclaration", "CatalogueCount"] {
		assert!(
			Selected.iter().any(|Each| Each == Expected),

			"affected Gate/Checks.rs must select {Expected}: {Selected:?}"
		);
	}
}

#[test]
fn GateIncrementalSelectsOwnedGateChecks() {

	let Request = Select::Request {
		Owners:vec![String::from("Maintain")],
		..Select::Request::default()
	};

	let Plan = Select::Build(&Root(), &Request).expect("owner plan");

	assert_eq!(Plan.Mode, Select::Mode::Selected);

	let Selected = Names(&Plan.Gates);

	for Expected in ["CodegenCheck", "TemplateCheck", "VerificationMatrixCheck"]
	{
		assert!(
			Selected.iter().any(|Each| Each == Expected),

			"owner Maintain must select {Expected}: {Selected:?}"
		);
	}

	assert!(!Plan.Validators.is_empty());
}

#[test]
fn GateIncrementalSelectsGeneratorGate() {

	let Request = Select::Request {
		Generators:vec![String::from("Maintain.Codegen.Endpoint")],
		..Select::Request::default()
	};

	let Plan = Select::Build(&Root(), &Request).expect("generator plan");

	assert_eq!(Plan.Mode, Select::Mode::Selected);

	assert!(
		Plan.Gates.iter().any(|Each| {
			Each.Name == "CodegenCheck"
				&& Each
					.Reasons
					.iter()
					.any(|Reason| Reason.contains("Maintain.Codegen.Endpoint"))
		}),

		"generator gate CodegenCheck must be selected: {:?}",

		Plan.Gates
	);
}

#[test]
fn GateIncrementalUnmappedFallsBackToFullPlan() {

	let Request = Select::Request {
		Affected:vec![String::from("Script/Unmapped_Example.rs")],
		..Select::Request::default()
	};

	let Plan = Select::Build(&Root(), &Request).expect("fallback plan");

	assert_eq!(Plan.Mode, Select::Mode::Full_Fallback);

	let Selected = Names(&Plan.Gates);

	for Check in Gate::Checks::All() {
		assert!(
			Selected.iter().any(|Each| Each == Check.Name),

			"fallback plan must include gate check {}",

			Check.Name
		);
	}

	for Gate in LibraryMaintain::Registry::Derivation_Gates() {
		assert!(
			Selected.iter().any(|Each| Each == Gate.Name),

			"fallback plan must include derivation gate {}",

			Gate.Name
		);
	}
}

#[test]
fn GateIncrementalFullPlanCoversEveryCheck() {

	let Plan =
		Select::Build(&Root(), &Select::Request::default()).expect("full plan");

	assert_eq!(Plan.Mode, Select::Mode::Full);

	let Selected = Names(&Plan.Gates);

	for Check in Gate::Checks::All() {
		assert!(
			Selected.iter().any(|Each| Each == Check.Name),

			"full plan must include gate check {}",

			Check.Name
		);
	}

	for Gate in LibraryMaintain::Registry::Derivation_Gates() {
		assert!(
			Selected.iter().any(|Each| Each == Gate.Name),

			"full plan must include derivation gate {}",

			Gate.Name
		);
	}
}

#[test]
fn GateIncrementalRunsSelectedCheckAndReportsUnknownGate() {

	let Outcomes = Gate::Incremental::Run_Selected_Names(
		&Root(),

		&[String::from("Catalogue")],

		&[],

		false,
	);

	assert_eq!(Outcomes.len(), 1);

	assert_eq!(Outcomes[0].Name, "Catalogue");

	assert!(Outcomes[0].Passed, "{}", Outcomes[0].Detail);

	let Unknown = Gate::Incremental::Run_Selected_Names(
		&Root(),

		&[String::from("MissingGate")],

		&[],

		false,
	);

	assert_eq!(Unknown.len(), 1);

	assert_eq!(Unknown[0].Name, "UnknownGate:MissingGate");

	assert!(!Unknown[0].Passed);
}

#[test]
fn GateIncrementalParallelOutcomeOrderAndUnknownGateOrderAreDeterministic() {

	let Names = vec![
		String::from("MissingGate"),

		String::from("AssemblyDeclaration"),

		String::from("Catalogue"),

		String::from("CatalogueCount"),

		String::from("AnotherMissing"),
	];

	let First =
		Gate::Incremental::Run_Selected_Names(&Root(), &Names, &[], false);

	let Second =
		Gate::Incremental::Run_Selected_Names(&Root(), &Names, &[], false);

	assert_eq!(First, Second, "parallel outcome rows must be deterministic");

	let Order:Vec<&str> = First.iter().map(|Each| Each.Name.as_str()).collect();

	assert_eq!(
		Order,

		vec![
			"Catalogue",

			"CatalogueCount",

			"AssemblyDeclaration",

			"UnknownGate:MissingGate",

			"UnknownGate:AnotherMissing",
		],

		"registry order must win and unknown gates must follow in input order"
	);

	assert!(
		First
			.iter()
			.filter(|Each| Each.Name.starts_with("UnknownGate:"))
			.all(|Each| !Each.Passed)
	);
}

#[test]
fn GateIncrementalCacheableDerivationGates() {

	for Always_Run in [
		"ValidationHarnessCheck",

		"PerformanceBudgetCheck",

		"BuildIntegralityCheck",

		"OwnershipMapCheck",

		"BuildOrderCheck",
	] {
		assert!(
			!Gate::Incremental::Cacheable_Derivation_Gate(Always_Run),

			"{Always_Run} must always run"
		);
	}

	for Cacheable in [
		"FeatureMatrixCheck",

		"FeatureCoreCheck",

	"FeatureCoverageCheck",

		"ConformanceGate",

		"WorkspaceTopologyCheck",

		"CommandWireCheck",
	] {
		assert!(
			Gate::Incremental::Cacheable_Derivation_Gate(Cacheable),

			"{Cacheable} must be cacheable"
		);
	}
}
