//! # Test::Derivation::Registration: every generator and domain is registered once
//!
//! ## Contract
//!
//! - `EveryCodegenVerbIsRegisteredInOperationsCLIAndLedger`: every
//!   `Codegen::Engine::Verb::Enum` variant is either in
//!   `Codegen::Engine::All::Operations::Const` (the one list the build and the
//!   `CodegenCheck` gate run) or in the non-operation set derived from the
//!   `Registry::Codegen::Verbs::Fn()` rows whose `Operation_Order` is none
//!   (`Reconcile` compares a Plan with an Export and generates nothing;
//!   `Profiles` outputs are owned by the `Maintain.Template` ledger row). Every
//!   operation has exactly one `Maintain.Codegen.<Name>` ledger row with the
//!   expected producer (`Maintain` for `Contract`, `Maintain Codegen <Name>`
//!   otherwise), a `CodegenCheck` or named Gate row and an existing source
//!   file; no `Maintain.Codegen.*` generator row exists without an operation.
//! - `DedicatedDomainVerbsAreRegisteredInCLI`: clap's command tree exposes
//!   `Codegen`, `Derivations` and the dedicated domain verbs `DecisionPolicy`,
//!   `StateAuthority`, `Ownership` and `WorkspaceTopology`.
//! - The codegen verb enum, `Codegen::Engine::All::Operations::Const` and
//!   `Registry::Codegen::Verbs::Fn()` derive from the one
//!   `Define_Codegen_Verb_Table!` declaration (`Registry::Codegen::Table`), so
//!   no hand-declared table-equality test remains; the operational
//!   classification and ledger rows stay covered by the first test.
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
//! - Gate-name membership is checked against the gate source text plus the
//!   Validate registry, not by executing every gate.
//!
//! Because: adding a generator or domain without its CLI, ledger or gate
//! registration is a compile/test failure instead of a silent orphan.

use std::path::PathBuf;

use bbtree::unsync::BBTreeSet;
use clap::{CommandFactory, ValueEnum};
use LibraryMaintain::{
	CLI::Root::CLIRootRow as CLIRoot,
	Codegen::Engine::{All::Operations, Verb::Enum as CodegenVerb},
	Registry,
};

const GateSource: &str = include_str!("../../Configuration/Source/Gate.rs");

const GateChecksSource: &str =
	include_str!("../../Configuration/Source/Gate/Checks.rs");

const DerivationGateSource: &str =
	include_str!("../../Configuration/Source/Gate/Derivation.rs");

fn root() -> PathBuf { TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR")) }

#[test]
fn EveryCodegenVerbIsRegisteredInOperationsCLIAndLedger() {
	let Root = root();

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
		"Codegen::Engine::Verb::Enum exposes no CLI spellings"
	);

	for Variant in &Variants {
		let Name = Variant.as_str();

		let Is_Non_Operation = Non_Operations.contains(&Name);

		assert!(
			Operation_Names.contains(Name) ^ Is_Non_Operation,
			"Codegen verb `{Name}` must be either in \
			 Codegen::Engine::All::Operations::Const (build + CodegenCheck \
			 gate) or in the explicit non-operation list"
		);
	}

	let Rows = ::GeneratorRegistry::Generator::Generators::Fn();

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
			Gate == "CodegenCheck"
				|| GateSource.contains(&format!("\"{Gate}\""))
				|| GateChecksSource.contains(&format!("\"{Gate}\""))
				|| DerivationGateSource.contains(&format!("\"{Gate}\"")),
			"{ID} gate `{Gate}` must be CodegenCheck or a named Gate row"
		);

		let Source = Row.Source.as_str();

		assert!(
			Root.join(Source).is_file(),
			"{ID} source `{Source}` does not exist"
		);
	}

	for Row in Rows {
		if let Some(Name) = Row.ID.strip_prefix("Maintain.Codegen.") {
			assert!(
				Operation_Names.contains(Name),
				"ledger row `{}` names a Codegen generator that is not \
				 in All::Operations::Const",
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

	assert!(
		Gates
			.iter()
			.any(|Each| Each.Name == "BuildOrderCheck" && Each.Needs_Root),
		"BuildOrderCheck gate row with Needs_Root"
	);

	assert!(
		Gates.iter().any(|Each| {
			Each.Name == "WorkspaceTopologyCheck" && Each.Needs_Root
		}),
		"WorkspaceTopologyCheck gate row with Needs_Root"
	);

	assert!(
		Gates.iter().any(|Each| {
			Each.Name == "PerformanceBudgetCheck" && Each.Needs_Root
		}),
		"PerformanceBudgetCheck gate row with Needs_Root"
	);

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
