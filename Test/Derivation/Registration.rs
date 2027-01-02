//! # Test::Derivation::Registration: every generator and domain is registered once
//!
//! ## Contract
//!
//! - `EveryCodegenVerbIsRegisteredInOperationsCLIAndLedger`: every
//!   `Registry::Codegen::Table::VerbTable::Enum` variant is either in
//!   `Registry::Codegen::Table::VerbTable::Operations::Const` (the one list the build and the
//!   `CodegenCheck` gate run) or in the non-operation set derived from the
//!   `Registry::Codegen::Verbs::Fn()` rows whose `Operation_Order` is none.
//!   Every operation has exactly one `Maintain.Codegen.<Name>` ledger row
//!   with the expected producer, a gate that resolves through typed
//!   `Gate::Checks` or `Registry::Derivation::Gates` rows, and a source file
//!   present in the derived `SourceInventory` snapshot; no
//!   `Maintain.Codegen.*` generator row exists without an operation.
//! - `DedicatedDomainVerbsAreRegisteredInCLI`: clap's command tree exposes
//!   `Codegen`, `Derivations` and the dedicated domain verbs `DecisionPolicy`,
//!   `StateAuthority`, `Ownership` and `WorkspaceTopology`.
//! - `RegistryDrivesValidatorsGatesAndCLIVerbs`:
//!   `Registry::Derivation::Gates::Fn()` is non-empty with described
//!   `BuildOrderCheck`, `WorkspaceTopologyCheck` and `PerformanceBudgetCheck`
//!   root-needing rows, every `::GeneratorRegistry::CLI::CLI_Verbs::Fn()` spelling is a
//!   real clap subcommand, and `Registry::Drift::Validate::Fn()` reports no
//!   findings.
//! - `MUST NOT` accept an unregistered generator or domain (the asserts above).
//!
//! ## Limits
//!
//! - Static registration proof only: it derives no domain and runs no gate.
//! - Gate membership is resolved through typed `Gate::Checks::Find` and
//!   `Registry::Derivation::Gates::Fn` rows; source existence is resolved
//!   through `Derivation::SourceInventory::Query::Require_Files`, not source
//!   text or path probing.
//!
//! Because: adding a generator or domain without its CLI, ledger or gate
//! registration is a compile/test failure instead of a silent orphan.

use std::path::PathBuf;

use bbtree::unsync::BBTreeSet;
use clap::{CommandFactory, ValueEnum};
use LibraryMaintain::{
	CLI::Root::CLIRootRow as CLIRoot,
	Derivation::SourceInventory::Query as Source_Query,
	Registry,
};
use LibraryMaintain::Registry::Codegen::Table::VerbTable::{
	Enum as CodegenVerb, Operations,
};

/// Whether `Name` is a typed bounded check or a derivation gate row.
fn Gate_Is_Registered(Name: &str) -> bool {
	LibraryMaintain::Gate::Checks::Find(Name).is_some()
		|| Registry::Derivation::Gates::Fn()
			.iter()
			.any(|Each| Each.Name == Name)
}

fn root() -> PathBuf { TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR")) }

#[test]
fn EveryCodegenVerbIsRegisteredInOperationsCLIAndLedger() {
	let Root = root();

	let Snapshot = Source_Query::Snapshot(&Root).expect("source inventory snapshot");

	let Operation_Names: BBTreeSet<&str> =
		Operations::Const.iter().map(|(Name, _)| *Name).collect();

	// Classified non-operation verbs come from the registry rows themselves.
	let Non_Operations: Vec<&str> = Registry::Codegen::Verbs::Fn()
		.iter()
		.filter(|Each| Each.Operation_Order.is_none())
		.map(|Each| Each.Name)
		.collect();

	let Variants: Vec<String> = CodegenVerb::value_variants()
		.iter()
		.filter_map(|Each| {
			Each.to_possible_value().map(|Value| Value.get_name().to_string())
		})
		.collect();

	assert!(
		!Variants.is_empty(),
		"Registry::Codegen::Table::VerbTable::Enum exposes no CLI spellings"
	);

	for Variant in &Variants {
		let Name = Variant.as_str();

		let Is_Non_Operation = Non_Operations.contains(&Name);

		assert!(
			Operation_Names.contains(Name) ^ Is_Non_Operation,
			"Codegen verb `{Name}` must be either in \
			 Registry::Codegen::Table::VerbTable::Operations::Const (build + CodegenCheck \
			 gate) or in the explicit non-operation list"
		);
	}

	let Rows = ::GeneratorRegistry::Generator::Generators::Fn();

	let mut Sources: Vec<&str> = Vec::new();

	for &(Name, _) in Operations::Const.iter() {
		let ID = format!("Maintain.Codegen.{Name}");

		let Matches: Vec<&::GeneratorRegistry::Generator::Struct> =
			Rows.iter().filter(|Each| Each.ID == ID.as_str()).collect();

		assert_eq!(
			Matches.len(),
			1,
			"generator `{ID}` must have exactly one Generators row in \
			 Registry::Generators()"
		);

		let Row = Matches[0];

		let Producer = match Name {
			"Contract" => String::from("Maintain"),

			_ => format!("Maintain Codegen {Name}"),
		};

		assert_eq!(Row.Producer, Producer.as_str(), "{ID} producer");

		let Gate = Row.Gate.as_str();

		assert!(
			Gate_Is_Registered(Gate),
			"{ID} gate `{Gate}` must resolve to a typed Gate::Checks row or \
			 Registry::Derivation::Gates row"
		);

		let Source = Row.Source.as_str();

		assert!(!Source.is_empty(), "{ID} ledger row has an empty source path");

		Sources.push(Source);
	}

	Source_Query::Require_Files(&Snapshot, &Sources)
		.unwrap_or_else(|Why| panic!("{Why}"));

	for Row in Rows {
		if let Some(Name) = Row.ID.strip_prefix("Maintain.Codegen.") {
			assert!(
				Operation_Names.contains(Name),
				"ledger row `{}` names a Codegen generator that is not \
				 in Registry::Codegen::Table::VerbTable::Operations::Const",
				Row.ID
			);
		}
	}
}

#[test]
fn DedicatedDomainVerbsAreRegisteredInCLI() {
	let Command = CLIRoot::command();

	let Names: BBTreeSet<String> = Command
		.get_subcommands()
		.map(|Each| Each.get_name().to_string())
		.collect();

	for Expected in [
		"Codegen",
		"Derivations",
		"DecisionPolicy",
		"StateAuthority",
		"Ownership",
		"WorkspaceTopology",
	] {
		assert!(
			Names.contains(Expected),
			"Maintain CLI has no `{Expected}` verb; registered verbs: {Names:?}"
		);
	}
}

#[test]
fn RegistryDrivesValidatorsGatesAndCLIVerbs() {
	let Gates = Registry::Derivation::Gates::Fn();

	assert!(!Gates.is_empty(), "no derivation gates registered");

	for Expected in ["BuildOrderCheck", "WorkspaceTopologyCheck", "PerformanceBudgetCheck"] {
		assert!(
			Gates.iter().any(|Each| Each.Name == Expected && Each.Needs_Root),
			"{Expected} gate row with Needs_Root"
		);
	}

	for Gate in Gates {
		assert!(!Gate.Name.is_empty(), "derivation gate with empty name");

		assert!(!Gate.Description.is_empty(), "{} gate description", Gate.Name);
	}

	let Command = CLIRoot::command();

	let Names: BBTreeSet<String> = Command
		.get_subcommands()
		.map(|Each| Each.get_name().to_string())
		.collect();

	for Verb in ::GeneratorRegistry::CLI::CLI_Verbs::Fn() {
		assert!(
			Names.contains(Verb.Name),
			"registry CLI verb `{}` is not a Maintain subcommand; registered: {Names:?}",
			Verb.Name
		);
	}

	let Findings = Registry::Drift::Validate::Fn();

	assert!(Findings.is_empty(), "registry findings: {Findings:?}");
}

#[test]
fn GeneratorRegistryCoverageHasNoUnmappedGeneratorsOrVerbs() {
	let Live = LibraryMaintain::Registry::Codegen::Coverage::Fn();

	assert!(Live.is_empty(), "generator/verb coverage issues: {Live:?}");

	let mut Unmapped = ::GeneratorRegistry::Generator::Generators::Fn()[0];

	Unmapped.ID = "Test.Unmapped";

	Unmapped.Verb = "";

	Unmapped.Outputs = &[];

	Unmapped.Gate = "";

	let Issues = LibraryMaintain::Registry::Codegen::Coverage::Issues(
		&[Unmapped],
		&[],
		&[],
		&|_: &str| -> bool { false },
		&|_: &str| -> &'static str { "" },
	);

	assert!(
		Issues.iter().any(|Each| Each.contains("no verb, artifact, gate or ledger mapping")),
		"unmapped generator must be reported: {Issues:?}"
	);

	assert!(
		Issues.iter().any(|Each| Each.contains("no ledger mapping")),
		"generator without ledger projection must be reported: {Issues:?}"
	);

	let mut Orphan_Verb = LibraryMaintain::Registry::Codegen::Verbs::Fn()[0];

	Orphan_Verb.Name = "TestVerb";

	Orphan_Verb.Operation_Order = Some(99);

	Orphan_Verb.Non_Operation = "";

	let Issues = LibraryMaintain::Registry::Codegen::Coverage::Issues(
		&[],
		&[Orphan_Verb],
		&[],
		&|_: &str| -> bool { true },
		&|_: &str| -> &'static str { "" },
	);

	assert!(
		Issues.iter().any(|Each| Each.contains("TestVerb") && Each.contains("generator")),
		"verb without generator must be reported: {Issues:?}"
	);
}
