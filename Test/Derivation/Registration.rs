//! # Test::Derivation::Registration: every generator and domain is registered once
//!
//! ## Contract
//!
//! - `EveryCatalogDomainIsRegisteredInCliLedgerAndGate`: every
//!   `Derivation::Catalog::All` row passes `Catalog::Validate`, has exactly one
//!   matching `Generation.json` row (`Catalog::Ledger_Findings` is empty), has
//!   a non-empty `Ledger.Gate` that is either a named row in `Gate::Fn` /
//!   `Gate::Derivation::Fn` or a registered `Validate::Registry` validator, and
//!   is reachable through `Catalog::Find` (the `Maintain Derivations`
//!   entrypoint). `Validate/Derivations.json` `Catalog.DomainCount` and
//!   `Catalog.Schema` equal the catalog.
//! - `EveryCodegenVerbIsRegisteredInOperationsCliAndLedger`: every
//!   `Codegen::Engine::Verb::Enum` variant is either in
//!   `Codegen::Engine::All::Operations::Const` (the one list the build and the
//!   `CodegenCheck` gate run) or in the explicit non-operation set (`Reconcile`
//!   compares a Plan with an Export and generates nothing; `Profiles` outputs
//!   are owned by the `Maintain.Template` ledger row). Every operation has
//!   exactly one `Maintain.Codegen.<Name>` ledger row with the discovered
//!   producer, gate `CodegenCheck` and an existing source file; no
//!   `Maintain.Codegen.*` generator row exists without an operation.
//! - `DedicatedDomainVerbsAreRegisteredInCli`: clap's command tree exposes
//!   `Codegen`, `Derivations` and the dedicated domain verbs `DecisionPolicy`
//!   and `StateAuthority`.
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

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use clap::{CommandFactory, ValueEnum};
use LibraryMaintain::{
	CLI::Root::Struct as CliRoot,
	Codegen::Engine::{All::Operations, Verb::Enum as CodegenVerb},
	Derivation::Catalog,
	Validate::Registry,
};

const GateSource:&str = include_str!("../../Configuration/Source/Gate.rs");

const DerivationGateSource:&str =
	include_str!("../../Configuration/Source/Gate/Derivation.rs");

fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }

#[test]
fn EveryCatalogDomainIsRegisteredInCliLedgerAndGate() {
	let Root = root();

	let Findings = Catalog::Validate();

	assert!(Findings.is_empty(), "catalog findings: {Findings:?}");

	let Ledger = Catalog::Ledger_Findings(&Root);

	assert!(Ledger.is_empty(), "catalog ledger findings: {Ledger:?}");

	let Validators:BTreeSet<&str> =
		Registry::All().into_iter().map(|Each| Each.Name).collect();

	for Each in Catalog::All() {
		let Gate = Each.Ledger.Gate;

		assert!(!Gate.is_empty(), "{} has an empty gate", Each.ID);

		let Named = GateSource.contains(&format!("\"{Gate}\""))
			|| DerivationGateSource.contains(&format!("\"{Gate}\""));

		assert!(
			Named || Validators.contains(Gate),
			"{} gate `{Gate}` is neither a named Gate::Fn/Gate::Derivation \
			 row nor a Validate::Registry validator",
			Each.ID
		);

		assert!(
			Catalog::Find(Each.ID).is_some(),
			"{} is not reachable through Catalog::Find",
			Each.ID
		);
	}

	let Text = std::fs::read_to_string(
		Root.join("Element/Maintain/Configuration/Validate/Derivations.json"),
	)
	.expect("Validate/Derivations.json readable");

	let Json:serde_json::Value =
		serde_json::from_str(&Text).expect("Validate/Derivations.json parses");

	let Catalog_Meta = Json.get("Catalog").expect("Catalog section");

	let Count = Catalog_Meta
		.get("DomainCount")
		.and_then(serde_json::Value::as_u64)
		.expect("Catalog.DomainCount");

	assert_eq!(
		Count as usize,
		Catalog::All().len(),
		"Validate/Derivations.json Catalog.DomainCount is stale; update it \
		 with the catalog row"
	);

	let Schema = Catalog_Meta
		.get("Schema")
		.and_then(serde_json::Value::as_str)
		.unwrap_or_default();

	assert_eq!(Schema, Catalog::Schema, "Derivations.json Catalog.Schema");
}

#[test]
fn EveryCodegenVerbIsRegisteredInOperationsCliAndLedger() {
	let Root = root();

	let Operation_Names:BTreeSet<&str> =
		Operations::Const.iter().map(|(Name, _)| *Name).collect();

	// Explicit non-operation verbs: neither is a discovered generator pass.
	let Non_Operations:&[(&str, &str)] = &[
		("Reconcile", "compares a Plan with an Export and generates nothing"),
		(
			"Profiles",
			"profile configs, pairings, aliases and descriptors are owned by \
			 the Maintain.Template ledger row",
		),
	];

	let Variants:Vec<String> = CodegenVerb::value_variants()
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

		let In_Operations = Operation_Names.contains(Name);

		let Is_Non_Operation =
			Non_Operations.iter().any(|(Each, _)| *Each == Name);

		assert!(
			In_Operations ^ Is_Non_Operation,
			"Codegen verb `{Name}` must be either in \
			 Codegen::Engine::All::Operations::Const (build + CodegenCheck \
			 gate) or in the explicit non-operation list"
		);
	}

	let Text = std::fs::read_to_string(
		Root.join("Element/Maintain/Model/Generation.json"),
	)
	.expect("Model/Generation.json readable");

	let Ledger:serde_json::Value =
		serde_json::from_str(&Text).expect("Model/Generation.json parses");

	let Rows:Vec<&serde_json::Value> = Ledger
		.get("Generators")
		.and_then(serde_json::Value::as_array)
		.map(|Each| Each.iter().collect())
		.unwrap_or_default();

	for &(Name, _) in Operations::Const {
		let ID = format!("Maintain.Codegen.{Name}");

		let Matches:Vec<&&serde_json::Value> = Rows
			.iter()
			.filter(|Each| {
				Each.get("ID").and_then(serde_json::Value::as_str)
					== Some(ID.as_str())
			})
			.collect();

		assert_eq!(
			Matches.len(),
			1,
			"generator `{ID}` must have exactly one Generators row in \
			 Model/Generation.json"
		);

		let Row = Matches[0];

		let Producer = match Name {
			"Contract" => String::from("Maintain"),

			_ => format!("Maintain Codegen {Name}"),
		};

		assert_eq!(
			Row.get("Producer").and_then(serde_json::Value::as_str),
			Some(Producer.as_str()),
			"{ID} producer"
		);

		let Gate = Row
			.get("Gate")
			.and_then(serde_json::Value::as_str)
			.expect("generator gate");

		assert!(
			Gate == "CodegenCheck"
				|| GateSource.contains(&format!("\"{Gate}\""))
				|| DerivationGateSource.contains(&format!("\"{Gate}\"")),
			"{ID} gate `{Gate}` must be CodegenCheck or a named Gate row"
		);

		let Source = Row
			.get("Source")
			.and_then(serde_json::Value::as_str)
			.expect("generator source");

		assert!(
			Root.join(Source).is_file(),
			"{ID} source `{Source}` does not exist"
		);
	}

	for Row in &Rows {
		if let Some(ID) = Row.get("ID").and_then(serde_json::Value::as_str) {
			if let Some(Name) = ID.strip_prefix("Maintain.Codegen.") {
				assert!(
					Operation_Names.contains(Name),
					"ledger row `{ID}` names a Codegen generator that is not \
					 in All::Operations::Const"
				);
			}
		}
	}
}

#[test]
fn DedicatedDomainVerbsAreRegisteredInCli() {
	let Command = CliRoot::command();

	let Names:BTreeSet<String> = Command
		.get_subcommands()
		.map(|Each| Each.get_name().to_string())
		.collect();

	for Expected in
		["Codegen", "Derivations", "DecisionPolicy", "StateAuthority"]
	{
		assert!(
			Names.contains(Expected),
			"Maintain CLI has no `{Expected}` verb; registered verbs: {Names:?}"
		);
	}
}
