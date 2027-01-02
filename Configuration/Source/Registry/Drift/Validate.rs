//! # Registry::Drift::Validate: structural and cross-table validation of the registry
//!
//! ## Contract
//!
//! - `Fn()`: checks duplicates, empty columns, policy vs outputs, certificate
//!   in outputs, codegen verb links, operation/enum order, gate resolution and
//!   behavior domain id/version across `Generators()`, `Derivations()` and
//!   `Other_Artifacts()`.
//!
//! ## Limits
//!
//! - Structural checks only; it never runs a generator, gate or validator, and
//!   reads only the compiled gate source literals for named gate resolution.

/// Structural and cross-table validation of the registry.
pub fn Fn() -> Vec<Finding> {
	let mut Findings: Vec<Finding> = Vec::new();

	let mut Seen_Generators: BBTreeSet<&'static str> = BBTreeSet::new();

	for Row in Generators() {
		for (Field, Value) in [
			("ID", Row.ID),
			("Owner", Row.Owner),
			("Producer", Row.Producer),
			("Source", Row.Source),
			("Version", Row.Version),
			("Schema", Row.Schema),
			("Regen", Row.Regen),
			("Policy", Row.Policy),
			("Status", Row.Status),
			("Renderer", Row.Renderer),
			("Gate", Row.Gate),
			("CertificatePolicy", Row.Certificate_Policy),
		] {
			if Value.is_empty() {
				Push::Fn(
					&mut Findings,
					"EmptyGeneratorField",
					format!("generator `{}` field {Field} is empty", Row.ID),
					Some(Row.ID),
				);
			}
		}

		if Row.Inputs.is_empty() {
			Push::Fn(
				&mut Findings,
				"EmptyGeneratorInputs",
				format!("generator `{}` declares no inputs", Row.ID),
				Some(Row.ID),
			);
		}

		let Outputs: Vec<String> =
			Row.Outputs.iter().map(|Each| (*Each).to_string()).collect();

		let Expected =
			::Generator::Provenance::Contract::Expected_Certificate_Policy(
				&Outputs,
				Row.Certificate,
				Row.Gate,
			);

		if !::Generator::Provenance::Contract::Certificate_Policy_Allowed(
			Row.Certificate_Policy,
		) {
			Push::Fn(
				&mut Findings,
				"UnknownCertificatePolicy",
				format!(
					"generator `{}` CertificatePolicy `{}` is not Canonical, \
					 GateOnly or DirectiveOnly",
					Row.ID, Row.Certificate_Policy
				),
				Some(Row.ID),
			);
		} else if !Expected.is_empty() && Row.Certificate_Policy != Expected {
			Push::Fn(
				&mut Findings,
				"CertificatePolicyMismatch",
				format!(
					"generator `{}` CertificatePolicy `{}` does not match its \
					 outputs, certificate and gate (expected `{Expected}`)",
					Row.ID, Row.Certificate_Policy
				),
				Some(Row.ID),
			);
		}

		if !Seen_Generators.insert(Row.ID) {
			Push::Fn(
				&mut Findings,
				"DuplicateGeneratorID",
				format!("generator `{}` is registered more than once", Row.ID),
				Some(Row.ID),
			);
		}

		if Row.ID.starts_with("Maintain.Codegen.") && Row.Verb.is_empty() {
			Push::Fn(
				&mut Findings,
				"CodegenGeneratorWithoutVerb",
				format!(
					"codegen generator `{}` does not name its `Codegen::Verbs::Fn` spelling",
					Row.ID
				),
				Some(Row.ID),
			);
		}

		if !Row.Verb.is_empty() {
			match Codegen::Verbs::Fn().iter().find(|Each| Each.Name == Row.Verb)
			{
				None => {
					Push::Fn(
						&mut Findings,
						"UnknownGeneratorVerb",
						format!(
							"generator `{}` names codegen verb `{}` which is not registered",
							Row.ID, Row.Verb
						),
						Some(Row.ID),
					)
				},

				Some(Verb) => {
					if Codegen::Ledger_ID::Fn(Verb) != Row.ID {
						Push::Fn(
							&mut Findings,
							"GeneratorVerbLedgerMismatch",
							format!(
								"generator `{}` verb `{}` owns ledger id `{}`",
								Row.ID,
								Row.Verb,
								Codegen::Ledger_ID::Fn(Verb)
							),
							Some(Row.ID),
						);
					}

					if Verb.Operation_Order.is_none() {
						Push::Fn(
							&mut Findings,
							"GeneratorVerbNotOperation",
							format!(
								"generator `{}` names non-operation verb `{}`",
								Row.ID, Row.Verb
							),
							Some(Row.ID),
						);
					}
				},
			}
		}
	}

	let mut Seen_Derivations: BBTreeSet<&'static str> = BBTreeSet::new();

	let mut Seen_Ledger: BBTreeSet<&'static str> = BBTreeSet::new();

	for Row in Derivations() {
		if Row.Section == Section::Generators
			&& !Generators().iter().any(|Each| Each.ID == Row.ID)
		{
			Push::Fn(
				&mut Findings,
				"MissingGeneratorRow",
				format!(
					"derivation `{}` names generator row `{}` which is not registered in Registry::Generators()",
					Row.ID, Row.ID
				),
				Some(Row.ID),
			);
		}

		if Row.ID.is_empty() {
			Push::Fn(
				&mut Findings,
				"EmptyID",
				String::from("a registered derivation has an empty id"),
				None,
			);
		}

		if Row.Version.is_empty() {
			Push::Fn(
				&mut Findings,
				"EmptyVersion",
				format!("derivation `{}` has an empty version", Row.ID),
				Some(Row.ID),
			);
		}

		if Row.Description.is_empty() {
			Push::Fn(
				&mut Findings,
				"EmptyDescription",
				format!("derivation `{}` has an empty description", Row.ID),
				Some(Row.ID),
			);
		}

		if Row.Verb.is_empty() {
			Push::Fn(
				&mut Findings,
				"EmptyVerb",
				format!("derivation `{}` has an empty CLI verb", Row.ID),
				Some(Row.ID),
			);
		}

		if !Seen_Derivations.insert(Row.ID) {
			Push::Fn(
				&mut Findings,
				"DuplicateID",
				format!("derivation `{}` is registered more than once", Row.ID),
				Some(Row.ID),
			);
		}

		if !Row.ID.chars().all(|Each| {
			Each.is_ascii_alphanumeric()
				|| matches!(Each, '.' | '_' | '-' | ':')
		}) {
			Push::Fn(
				&mut Findings,
				"InvalidID",
				format!(
					"derivation `{}` id must be ASCII letters, digits or . _ - :",
					Row.ID
				),
				Some(Row.ID),
			);
		}

		let Ledger = Row.Ledger;

		for (Field, Value) in [
			("ID", Ledger.ID),
			("Domain", Ledger.Domain),
			("Producer", Ledger.Producer),
			("Source", Ledger.Source),
			("Version", Ledger.Version),
			("Schema", Ledger.Schema),
			("Regen", Ledger.Regen),
			("Policy", Ledger.Policy),
			("Gate", Ledger.Gate),
		] {
			if Value.is_empty() {
				Push::Fn(
					&mut Findings,
					"EmptyLedgerField",
					format!(
						"derivation `{}` ledger field {Field} is empty",
						Row.ID
					),
					Some(Row.ID),
				);
			}
		}

		if !Seen_Ledger.insert(Ledger.ID) {
			Push::Fn(
				&mut Findings,
				"DuplicateLedgerID",
				format!(
					"derivation `{}` ledger id `{}` is projected more than once",
					Row.ID, Ledger.ID
				),
				Some(Row.ID),
			);
		}

		if Ledger.Inputs.is_empty() {
			Push::Fn(
				&mut Findings,
				"EmptyLedgerInputs",
				format!(
					"derivation `{}` ledger row declares no inputs",
					Row.ID
				),
				Some(Row.ID),
			);
		}

		if !::Generator::Provenance::Contract::Policy_Allowed(Ledger.Policy) {
			Push::Fn(
				&mut Findings,
				"UnknownLedgerPolicy",
				format!(
					"derivation `{}` ledger policy `{}` is not CheckedIn, BuildOnly, Mixed or DirectiveOnly",
					Row.ID, Ledger.Policy
				),
				Some(Row.ID),
			);
		} else {
			let Outputs: Vec<String> =
				Ledger.Outputs.iter().map(|Each| (*Each).to_string()).collect();

			let Expected =
				::Generator::Provenance::Contract::Expected_Policy(&Outputs);

			if Ledger.Policy != Expected {
				Push::Fn(
					&mut Findings,
					"LedgerPolicyMismatch",
					format!(
						"derivation `{}` ledger policy `{}` does not match its outputs (expected `{Expected}`)",
						Row.ID, Ledger.Policy
					),
					Some(Row.ID),
				);
			}

			let Expected_Certificate =
				::Generator::Provenance::Contract::Expected_Certificate_Policy(
					&Outputs,
					Ledger.Certificate,
					Ledger.Gate,
				);

			if !::Generator::Provenance::Contract::Certificate_Policy_Allowed(
				Ledger.Certificate_Policy,
			) {
				Push::Fn(
					&mut Findings,
					"UnknownCertificatePolicy",
					format!(
						"derivation `{}` CertificatePolicy `{}` is not \
						 Canonical, GateOnly or DirectiveOnly",
						Row.ID, Ledger.Certificate_Policy
					),
					Some(Row.ID),
				);
			} else if !Expected_Certificate.is_empty()
				&& Ledger.Certificate_Policy != Expected_Certificate
			{
				Push::Fn(
					&mut Findings,
					"CertificatePolicyMismatch",
					format!(
						"derivation `{}` CertificatePolicy `{}` does not \
						 match its outputs, certificate and gate (expected \
						 `{Expected_Certificate}`)",
						Row.ID, Ledger.Certificate_Policy
					),
					Some(Row.ID),
				);
			}
		}

		if !Ledger.Certificate.is_empty()
			&& !Ledger.Outputs.iter().any(|Each| *Each == Ledger.Certificate)
		{
			Push::Fn(
				&mut Findings,
				"LedgerCertificateNotOutput",
				format!(
					"derivation `{}` certificate `{}` is not one of its declared outputs",
					Row.ID, Ledger.Certificate
				),
				Some(Row.ID),
			);
		}
	}

	// Other artifacts: Rest fact families, generated VS Code absorption
	// consumers and the shared template/build/registry artifacts. They share
	// the ledger id namespace with the derivation rows above, so `Seen_Ledger`
	// rejects duplicates within and across both tables.
	let mut Seen_Artifact_Orders: BBTreeSet<u8> = BBTreeSet::new();

	for Row in Other_Artifacts() {
		let Ledger = Row.Ledger;

		if Row.Order == 0 || !Seen_Artifact_Orders.insert(Row.Order) {
			Push::Fn(
				&mut Findings,
				"InvalidArtifactOrder",
				format!(
					"artifact `{}` order {} is zero or repeated",
					Ledger.ID, Row.Order
				),
				Some(Ledger.ID),
			);
		}

		if !Ledger.ID.is_empty()
			&& !Ledger.ID.chars().all(|Each| {
				Each.is_ascii_alphanumeric()
					|| matches!(Each, '.' | '_' | '-' | ':')
			}) {
			Push::Fn(
				&mut Findings,
				"InvalidArtifactID",
				format!(
					"artifact `{}` id must be ASCII letters, digits or . _ - :",
					Ledger.ID
				),
				Some(Ledger.ID),
			);
		}

		for (Field, Value) in [
			("ID", Ledger.ID),
			("Domain", Ledger.Domain),
			("Producer", Ledger.Producer),
			("Source", Ledger.Source),
			("Version", Ledger.Version),
			("Schema", Ledger.Schema),
			("Regen", Ledger.Regen),
			("Policy", Ledger.Policy),
			("Gate", Ledger.Gate),
			("CertificatePolicy", Ledger.Certificate_Policy),
		] {
			if Value.is_empty() {
				Push::Fn(
					&mut Findings,
					"EmptyArtifactField",
					format!("artifact `{}` field {Field} is empty", Ledger.ID),
					Some(Ledger.ID),
				);
			}
		}

		if !Seen_Ledger.insert(Ledger.ID) {
			Push::Fn(
				&mut Findings,
				"DuplicateLedgerID",
				format!(
					"artifact `{}` ledger id `{}` is projected more than once",
					Ledger.ID, Ledger.ID
				),
				Some(Ledger.ID),
			);
		}

		if Ledger.Inputs.is_empty() {
			Push::Fn(
				&mut Findings,
				"EmptyArtifactInputs",
				format!("artifact `{}` declares no inputs", Ledger.ID),
				Some(Ledger.ID),
			);
		}

		if !::Generator::Provenance::Contract::Policy_Allowed(Ledger.Policy) {
			Push::Fn(
				&mut Findings,
				"UnknownArtifactPolicy",
				format!(
					"artifact `{}` policy `{}` is not CheckedIn, BuildOnly, Mixed or DirectiveOnly",
					Ledger.ID, Ledger.Policy
				),
				Some(Ledger.ID),
			);
		} else {
			let Outputs: Vec<String> =
				Ledger.Outputs.iter().map(|Each| (*Each).to_string()).collect();

			let Expected =
				::Generator::Provenance::Contract::Expected_Policy(&Outputs);

			if Ledger.Policy != Expected {
				Push::Fn(
					&mut Findings,
					"ArtifactPolicyMismatch",
					format!(
						"artifact `{}` policy `{}` does not match its outputs (expected `{Expected}`)",
						Ledger.ID, Ledger.Policy
					),
					Some(Ledger.ID),
				);
			}

			let Expected_Certificate =
				::Generator::Provenance::Contract::Expected_Certificate_Policy(
					&Outputs,
					Ledger.Certificate,
					Ledger.Gate,
				);

			if !::Generator::Provenance::Contract::Certificate_Policy_Allowed(
				Ledger.Certificate_Policy,
			) {
				Push::Fn(
					&mut Findings,
					"UnknownCertificatePolicy",
					format!(
						"artifact `{}` CertificatePolicy `{}` is not Canonical, GateOnly or DirectiveOnly",
						Ledger.ID, Ledger.Certificate_Policy
					),
					Some(Ledger.ID),
				);
			} else if !Expected_Certificate.is_empty()
				&& Ledger.Certificate_Policy != Expected_Certificate
			{
				Push::Fn(
					&mut Findings,
					"CertificatePolicyMismatch",
					format!(
						"artifact `{}` CertificatePolicy `{}` does not match its outputs, certificate and gate (expected `{Expected_Certificate}`)",
						Ledger.ID, Ledger.Certificate_Policy
					),
					Some(Ledger.ID),
				);
			}
		}

		if !Ledger.Certificate.is_empty()
			&& !Ledger.Outputs.iter().any(|Each| *Each == Ledger.Certificate)
		{
			Push::Fn(
				&mut Findings,
				"ArtifactCertificateNotOutput",
				format!(
					"artifact `{}` certificate `{}` is not one of its declared outputs",
					Ledger.ID, Ledger.Certificate
				),
				Some(Ledger.ID),
			);
		}
	}

	// Codegen verbs: enum variants, names, order, operations and ledger links.
	let mut Seen_Verbs: BBTreeSet<&'static str> = BBTreeSet::new();

	let mut Seen_Operation_Order: BBTreeSet<u8> = BBTreeSet::new();

	for Verb in Codegen::Verbs::Fn() {
		if !Seen_Verbs.insert(Verb.Name) {
			Push::Fn(
				&mut Findings,
				"DuplicateCodegenVerb",
				format!(
					"codegen verb `{}` is registered more than once",
					Verb.Name
				),
				Some(Verb.Name),
			);
		}

		match Verb.Operation_Order {
			Some(Order) => {
				if !Seen_Operation_Order.insert(Order) {
					Push::Fn(
						&mut Findings,
						"DuplicateCodegenOperationOrder",
						format!(
							"codegen verb `{}` repeats operation order {Order}",
							Verb.Name
						),
						Some(Verb.Name),
					);
				}

				if !Verb.Non_Operation.is_empty() {
					Push::Fn(
						&mut Findings,
						"CodegenOperationClassified",
						format!(
							"codegen verb `{}` is both an operation and classified non-operation",
							Verb.Name
						),
						Some(Verb.Name),
					);
				}
			},

			None => {
				if Verb.Non_Operation.is_empty() {
					Push::Fn(
						&mut Findings,
						"CodegenVerbUnclassified",
						format!(
							"codegen verb `{}` is neither an operation nor classified non-operation",
							Verb.Name
						),
						Some(Verb.Name),
					);
				}

				if !Codegen::Ledger_ID::Fn(Verb).is_empty() {
					Push::Fn(
						&mut Findings,
						"CodegenNonOperationLedger",
						format!(
							"non-operation codegen verb `{}` claims ledger id `{}`",
							Verb.Name,
							Codegen::Ledger_ID::Fn(Verb)
						),
						Some(Verb.Name),
					);
				}
			},
		}

		if Verb.Operation_Order.is_some() {
			let Matches = Generators()
				.iter()
				.filter(|Each| {
					Each.Verb == Verb.Name
						&& Each.ID.strip_prefix("Maintain.Codegen.")
							== Some(Verb.Name)
				})
				.count();

			if Matches != 1 {
				Push::Fn(
					&mut Findings,
					"CodegenLedgerLink",
					format!(
						"codegen verb `{}` has {Matches} matching generator rows, expected 1",
						Verb.Name
					),
					Some(Verb.Name),
				);
			}
		}
	}

	// `Registry::Codegen::Table::VerbTable::Enum`, `Registry::Codegen::Table::VerbTable::Operations::Const` and `Codegen::Verbs::Fn()` all derive
	// from the one `VerbTable` declaration, so enum spelling/order and
	// operation-order drift checks are tautological and pruned; the authored
	// `Operation_Order` uniqueness and non-operation classification checks
	// remain below.

	// Gate and validator names must be unique.
	let mut Seen_Gates: BBTreeSet<&'static str> = BBTreeSet::new();

	for Each in Derivation::Gates::Fn() {
		if Each.Name.is_empty() || !Seen_Gates.insert(Each.Name) {
			Push::Fn(
				&mut Findings,
				"DuplicateGate",
				format!(
					"derivation gate `{}` is empty or registered more than once",
					Each.Name
				),
				Some(Each.Name),
			);
		}
	}

	let mut Seen_Validators: BBTreeSet<&'static str> = BBTreeSet::new();

	for Each in Validators::Fn() {
		if Each.Name.is_empty() || !Seen_Validators.insert(Each.Name) {
			Push::Fn(
				&mut Findings,
				"DuplicateValidator",
				format!(
					"validator `{}` is empty or registered more than once",
					Each.Name
				),
				Some(Each.Name),
			);
		}
	}

	let Gate_Source = include_str!("../../Gate.rs");

	let Gate_Checks_Source = include_str!("../../Gate/Checks.rs");

	let Derivation_Gate_Source = include_str!("../../Gate/Derivation.rs");

	for Row in Derivations() {
		let Gate = Row.Ledger.Gate;

		if !(Seen_Gates.contains(Gate)
			|| Seen_Validators.contains(Gate)
			|| (Gate_Source.contains(&format!("\"{Gate}\""))
				|| Gate_Checks_Source.contains(&format!("\"{Gate}\""))
				|| Derivation_Gate_Source.contains(&format!("\"{Gate}\""))))
		{
			Push::Fn(
				&mut Findings,
				"UnresolvedGate",
				format!(
					"derivation `{}` gate `{Gate}` is neither a derivation gate, a validator nor a named Gate::Fn row",
					Row.ID
				),
				Some(Row.ID),
			);
		}
	}

	for Row in Other_Artifacts() {
		let Gate = Row.Ledger.Gate;

		if !(Seen_Gates.contains(Gate)
			|| Seen_Validators.contains(Gate)
			|| (Gate_Source.contains(&format!("\"{Gate}\""))
				|| Gate_Checks_Source.contains(&format!("\"{Gate}\""))
				|| Derivation_Gate_Source.contains(&format!("\"{Gate}\""))))
		{
			Push::Fn(
				&mut Findings,
				"UnresolvedArtifactGate",
				format!(
					"artifact `{}` gate `{Gate}` is neither a derivation gate, a validator nor a named Gate::Fn row",
					Row.Ledger.ID
				),
				Some(Row.Ledger.ID),
			);
		}
	}

	// Catalog behavior must match the registry's domain id/version for every
	// row.
	let Behaviors = crate::Derivation::Catalog::Behavior_Domain_IDs();

	let mut Seen_Behaviors: BBTreeSet<&'static str> = BBTreeSet::new();

	for (Behavior_ID, Domain_ID, Domain_Version) in Behaviors {
		Seen_Behaviors.insert(Behavior_ID);

		match Find_Derivation(Behavior_ID) {
			None => {
				Push::Fn(
					&mut Findings,
					"OrphanBehavior",
					format!(
						"catalog behavior `{Behavior_ID}` has no Registry::Derivations row"
					),
					Some(Behavior_ID),
				)
			},

			Some(Row) => {
				if Row.ID != Domain_ID {
					Push::Fn(
						&mut Findings,
						"BehaviorIDDrift",
						format!(
							"catalog behavior `{Behavior_ID}` implements domain id `{Domain_ID}`"
						),
						Some(Row.ID),
					);
				}

				if Row.Version != Domain_Version {
					Push::Fn(
						&mut Findings,
						"BehaviorVersionDrift",
						format!(
							"derivation `{}` registry version `{}` != implemented VERSION `{Domain_Version}`",
							Row.ID, Row.Version
						),
						Some(Row.ID),
					);
				}
			},
		}
	}

	for Row in Derivations() {
		if !Seen_Behaviors.contains(Row.ID) {
			Push::Fn(
				&mut Findings,
				"MissingBehavior",
				format!(
					"derivation `{}` has no Catalog behavior (Run/Emit/Check) registered",
					Row.ID
				),
				Some(Row.ID),
			);
		}
	}

	let mut Seen_CLI: BBTreeSet<&'static str> = BBTreeSet::new();

	for Each in CLI_Verbs() {
		if Each.Name.is_empty() || !Seen_CLI.insert(Each.Name) {
			Push::Fn(
				&mut Findings,
				"DuplicateCliVerb",
				format!(
					"CLI verb `{}` is empty or registered more than once",
					Each.Name
				),
				Some(Each.Name),
			);
		}
	}

	Findings
}

use bbtree::unsync::BBTreeSet;
use Hosted::Derivation::Finding;
use ::GeneratorRegistry::CLI::CLI_Verbs::Fn as CLI_Verbs;
use ::GeneratorRegistry::Derivation::Derivations::Fn as Derivations;
use ::GeneratorRegistry::Derivation::Find_Derivation::Fn as Find_Derivation;
use ::GeneratorRegistry::Generator::Generators::Fn as Generators;
use ::GeneratorRegistry::Artifact::Other_Artifacts::Fn as Other_Artifacts;
use ::GeneratorRegistry::Ledger::Section::Enum as Section;

use crate::Registry::{Codegen, Derivation, Validators};
use super::Push;
