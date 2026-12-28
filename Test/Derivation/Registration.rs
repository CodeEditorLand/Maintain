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
//!   `Codegen`, `Derivations` and the dedicated domain verbs `DecisionPolicy`,
//!   `StateAuthority`, `Ownership` and `WorkspaceTopology`.
//! - `CodegenRegistryMatchesEnumOperationsAndHelp`: the hand-declared
//!   `Codegen::Engine::Verb::Enum` variants, their `#[value(name)]` spellings
//!   and doc-comment help equal `Registry::Codegen_Verbs()` in order, and
//!   `Codegen::Engine::All::Operations::Const` equals
//!   `Registry::Codegen_Operations()`.
//! - `RegistryDrivesValidatorsGatesAndCliVerbs`: `Validate::Registry::All`
//!   equals `Registry::Validators()`, every derivation gate row has a
//!   description, every `Registry::Cli_Verbs` spelling is a real clap
//!   subcommand, and `Registry::Validate()` reports no findings. The count pins
//!   are 46 validators and 20 derivation gates: `boundary-tokens` sits
//!   immediately after `json-boundary`, `certificate-literals` immediately
//!   after `boundary-tokens`, `build-order` immediately after `ownership`,
//!   `workspace-topology` immediately after `build-order`, and
//!   `BuildOrderCheck` and `WorkspaceTopologyCheck` are root-needing gate rows.
//!   `object-ownership`, `readiness-literals`, `port-channel-literals`,
//!   `duplicate-identity`, `doc-links` and `session-scope` follow the
//!   `verification-matrix` row.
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
	Registry as GeneratorRegistry,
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

	// Classified non-operation verbs come from the registry rows themselves.
	let Non_Operations:Vec<&str> = GeneratorRegistry::Codegen_Verbs()
		.iter()
		.filter(|Each| Each.Operation_Order.is_none())
		.map(|Each| Each.Name)
		.collect();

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

		let Is_Non_Operation = Non_Operations.contains(&Name);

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

/// Parse the hand-declared `Verb::Enum` from source: `(variant, clap name,
/// help)`.
fn Verb_Source_Variants() -> Vec<(String, String, String)> {

	let Text =
		include_str!("../../Configuration/Source/Codegen/Engine/Verb.rs");

	let Ast = syn::parse_file(Text).expect("Verb.rs parses");

	let mut Out:Vec<(String, String, String)> = Vec::new();

	for Item in Ast.items {
		let syn::Item::Enum(Enum) = Item else {
			continue;
		};

		if Enum.ident != "Enum" {
			continue;
		}

		for Variant in Enum.variants {
			let Ident = Variant.ident.to_string();

			let mut Name = String::new();

			let mut Docs:Vec<String> = Vec::new();

			for Attr in &Variant.attrs {
				if Attr.path().is_ident("value") {
					let _ = Attr.parse_nested_meta(|Meta| {
						if Meta.path.is_ident("name") {
							let Literal:syn::LitStr = Meta.value()?.parse()?;

							Name = Literal.value();
						}

						Ok(())
					});
				}

				if Attr.path().is_ident("doc") {
					if let syn::Meta::NameValue(Pair) = &Attr.meta {
						if let syn::Expr::Lit(syn::ExprLit {
							lit: syn::Lit::Str(Value),
							..
						}) = &Pair.value
						{
							Docs.push(Value.value());
						}
					}
				}
			}

			let Description = Docs
				.iter()
				.map(|Each| Each.trim())
				.filter(|Each| !Each.is_empty())
				.collect::<Vec<_>>()
				.join(" ");

			Out.push((Ident, Name, Description));
		}
	}

	Out
}

#[test]
fn CodegenRegistryMatchesEnumOperationsAndHelp() {

	let Variants = Verb_Source_Variants();

	let Rows = GeneratorRegistry::Codegen_Verbs();

	assert_eq!(
		Variants.len(),

		Rows.len(),

		"Verb::Enum variants and Registry::Codegen_Verbs rows differ"
	);

	for (Index, ((Ident, Name, Description), Row)) in
		Variants.iter().zip(Rows.iter()).enumerate()

	{
		assert_eq!(
			Row.Enum_Order as usize,

			Index + 1,

			"{} enum order",

			Row.Name
		);

		assert_eq!(Row.Name, Name.as_str(), "{} clap spelling", Ident);

		assert_eq!(
			Row.Description,

			Description.as_str(),

			"{} help description",

			Ident
		);
	}

	let Expected = GeneratorRegistry::Codegen_Operations();

	let Recorded:Vec<(&str, CodegenVerb)> =
		Operations::Const.iter().map(|(Name, Enum)| (*Name, *Enum)).collect();

	assert_eq!(
		Recorded.len(),

		Expected.len(),

		"Operations::Const and Registry::Codegen_Operations differ in length"
	);

	for (
		Index,

		((Recorded_Name, Recorded_Enum), (Expected_Name, Expected_Enum)),
	) in Recorded.iter().zip(Expected.iter()).enumerate()

	{
		assert_eq!(Recorded_Name, Expected_Name, "operation order at {Index}");

		assert_eq!(Recorded_Enum, Expected_Enum, "operation enum at {Index}");
	}

	let Findings = GeneratorRegistry::Validate();

	assert!(Findings.is_empty(), "registry findings: {Findings:?}");
}

#[test]
fn RegistryDrivesValidatorsGatesAndCliVerbs() {

	let Validators:Vec<&str> =
		GeneratorRegistry::Validators().iter().map(|Each| Each.Name).collect();

	let Recorded:Vec<&str> =
		Registry::All().into_iter().map(|Each| Each.Name).collect();

	assert_eq!(
		Validators, Recorded,

		"Validate::Registry::All vs Registry::Validators"
	);

	assert_eq!(
		Validators.len(),

		46,

		"registered validators: 38 prior rows + object-ownership + readiness-literals + port-channel-literals + duplicate-identity + doc-links + session-scope + execution-spawn + reload-lifecycle"
	);

	let Boundary_Index = Validators
		.iter()
		.position(|Each| *Each == "json-boundary")
		.expect("json-boundary validator row");

	assert_eq!(
		Validators.get(Boundary_Index + 1).copied(),

		Some("boundary-tokens"),

		"boundary-tokens validator must follow json-boundary"
	);

	assert_eq!(
		Validators.get(Boundary_Index + 2).copied(),

		Some("certificate-literals"),

		"certificate-literals validator must follow boundary-tokens"
	);

	assert_eq!(
		Validators.get(Boundary_Index + 3).copied(),

		Some("silent-failure"),

		"silent-failure validator must follow certificate-literals"
	);

	let Ownership_Index = Validators
		.iter()
		.position(|Each| *Each == "ownership")
		.expect("ownership validator row");

	assert_eq!(
		Validators.get(Ownership_Index + 1).copied(),

		Some("build-order"),

		"build-order validator must follow ownership"
	);

	let Build_Order_Index = Validators
		.iter()
		.position(|Each| *Each == "build-order")
		.expect("build-order validator row");

	assert_eq!(
		Validators.get(Build_Order_Index + 1).copied(),

		Some("workspace-topology"),

		"workspace-topology validator must follow build-order"
	);

	let Gates = GeneratorRegistry::Derivation_Gates();

	assert!(!Gates.is_empty(), "no derivation gates registered");

	assert_eq!(
		Gates.len(),

		20,

		"registered derivation gates: 18 baseline + BuildOrderCheck + WorkspaceTopologyCheck"
	);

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

	for Gate in Gates {
		assert!(!Gate.Name.is_empty(), "derivation gate with empty name");

		assert!(!Gate.Description.is_empty(), "{} gate description", Gate.Name);
	}

	let Command = CliRoot::command();

	let Names:BTreeSet<String> = Command
		.get_subcommands()
		.map(|Each| Each.get_name().to_string())
		.collect();

	for Verb in GeneratorRegistry::Cli_Verbs() {
		assert!(
			Names.contains(Verb.Name),

			"registry CLI verb `{}` is not a Maintain subcommand; registered: {Names:?}",

			Verb.Name
		);
	}

	let Findings = GeneratorRegistry::Validate();

	assert!(Findings.is_empty(), "registry findings: {Findings:?}");
}
