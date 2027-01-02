//! # Maintain::Functionality::Claims: one claim table over every Maintain generator, derivation, validator, gate, check and test row
//!
//! ## Contract
//!
//! - `Rows()` builds the ONE claim view over the Maintain owner tables:
//!   `Registry::Validators::Fn`, `Registry::Derivation::Gates::Fn`,
//!   `Registry::Codegen::Verbs::Fn`, `GeneratorRegistry::Generator::Generators::Fn`,
//!   `GeneratorRegistry::Derivation::Derivations::Fn`, `Gate::Checks::All`,
//!   `crate::VerificationMatrix::Rows` and
//!   `VerificationMatrix::Registry::Gaps`.
//! - Every claim is a canonical `Common::Notice::Row<ClaimKind>` Container with
//!   a typed body `ClaimFields { ID, Kind, Owner, Subject, Anchor }` and the
//!   `Validate_Claim` Kind hook.
//! - `Validate()` refuses duplicate `(Kind, Subject)` claims (one owner per
//!   claim) and validates every row; `Unresolved_Anchors()` refuses a generator
//!   or derivation gate anchor that does not resolve to a validator, derivation
//!   gate or bounded gate check claim.
//! - The `Derive*` generator crates are implementation sources of the
//!   registered `GeneratorRegistry::Generator::Generators::Fn` rows (linked through
//!   `Generator.Verb` and the derivation ledger); they carry no separate
//!   generator claim, so no duplicate claim row is emitted.
//!
//! ## Limits
//!
//! - Read-only projection and validation; persistence and publication stay with
//!   Store::Derived and the Maintain derivation graph (task-129).

/// One functionality claim row body: kind, owner, subject and evidence anchor.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ClaimFields {
	/// Stable claim identity (`Claim:<Kind>:<Subject>`).
	pub ID: String,

	/// Claim kind (`Validator`, `DerivationGate`, `CodegenVerb`, `Generator`,
	/// `Derivation`, `Check`, `VerificationRow`, `VerificationGap`).
	pub Kind: String,

	/// Owning plane/owner.
	pub Owner: String,

	/// Claimed subject name or id.
	pub Subject: String,

	/// Evidence anchor (source file or owning module).
	pub Anchor: String,
}

/// Validates one claim row: identity, kind and subject are required.
pub fn Validate_Claim(Row: &ClaimFields) -> Result<(), String> {
	if Row.ID.trim().is_empty()
		|| Row.Kind.trim().is_empty()
		|| Row.Subject.trim().is_empty()
	{
		return Err(format!(
			"claim `{}`: ID, Kind and Subject are required",
			Row.ID
		));
	}

	Ok(())
}

Common::Define_Notice_Kind!(
	ClaimKind,
	"FunctionalityClaim",
	ClaimFields,
	Columns = ["ID", "Kind", "Owner", "Subject", "Anchor"],
	Validate = Validate_Claim
);

/// Canonical claim Container row.
pub type Claim = Common::Notice::Row<ClaimKind>;

/// Builds one claim row with a stable identity.
fn Claim_Of(Kind: &str, Subject: &str, Owner: &str, Anchor: &str) -> Claim {
	Claim::From_Body(
		format!("Claim:{Kind}:{Subject}"),
		ClaimFields {
			ID: format!("Claim:{Kind}:{Subject}"),
			Kind: Kind.to_string(),
			Owner: Owner.to_string(),
			Subject: Subject.to_string(),
			Anchor: Anchor.to_string(),
		},
	)
}

/// Every claim row across the Maintain owner tables.
pub fn Rows() -> Vec<Claim> {
	let mut Out: Vec<Claim> = Vec::new();

	for Row in crate::Registry::Validators::Fn() {
		Out.push(Claim_Of(
			"Validator",
			Row.Name,
			"Maintain",
			"Element/Maintain/Configuration/Source/Registry/Validators.rs",
		));
	}

	for Row in crate::Registry::Derivation::Gates::Fn() {
		Out.push(Claim_Of(
			"DerivationGate",
			Row.Name,
			"Maintain",
			"Element/Maintain/Configuration/Source/Registry/Derivation/Gates.rs",
		));
	}

	for Row in crate::Registry::Codegen::Verbs::Fn() {
		Out.push(Claim_Of(
			"CodegenVerb",
			Row.Name,
			"Maintain",
			"Element/Maintain/Configuration/Source/Registry/Codegen/Table.rs",
		));
	}

	for Row in ::GeneratorRegistry::Generator::Generators::Fn() {
		Out.push(Claim_Of(
			"Generator",
			Row.ID,
			Row.Owner,
			"Element/Maintain/GeneratorRegistry/Source/Generator/Generators.rs",
		));
	}

	for Row in ::GeneratorRegistry::Derivation::Derivations::Fn() {
		Out.push(Claim_Of(
			"Derivation",
			Row.ID,
			"Maintain",
			"Element/Maintain/GeneratorRegistry/Source/Derivation/Derivations.rs",
		));
	}

	for Row in crate::Gate::Checks::All() {
		Out.push(Claim_Of(
			"Check",
			Row.Name,
			"Maintain",
			"Element/Maintain/Configuration/Source/Gate/Checks.rs",
		));
	}

	for Row in crate::VerificationMatrix::Rows() {
		Out.push(Claim_Of("VerificationRow", Row.ID, "Maintain", Row.Source));
	}

	for Row in ::VerificationMatrix::Registry::Gaps() {
		Out.push(Claim_Of(
			"VerificationGap",
			Row.ID,
			"Maintain",
			"Element/Maintain/VerificationMatrix/Source/Registry.rs",
		));
	}

	Out
}

/// Validates claim rows and refuses duplicate `(Kind, Subject)` claims (one
/// owner per claim).
pub fn Validate_Claim_Rows(Rows: &[Claim]) -> Result<(), String> {
	let mut Seen: BBTreeMap<(String, String), String> = BBTreeMap::new();

	for Row in Rows {
		Row.Validate()?;

		let Key = (Row.Body.Kind.clone(), Row.Body.Subject.clone());

		if let Some(Existing) = Seen.get(&Key) {
			return Err(format!(
				"claim `{}` duplicates `{}`",
				Row.Body.ID, Existing
			));
		}

		Seen.insert(Key, Row.Body.ID.clone());
	}

	Ok(())
}

/// Validates every claim row and refuses duplicate `(Kind, Subject)` claims
/// (one owner per claim).
pub fn Validate() -> Result<(), String> { Validate_Claim_Rows(&Rows()) }

/// Refuses generator/derivation gate anchors that do not resolve to a
/// validator, derivation gate or bounded check claim.
pub fn Unresolved_Anchor_Rows(
	Rows: &[Claim],

	Anchors: &[(&str, &str, &str)],
) -> Vec<String> {
	let mut Names: BBTreeMap<String, bool> = BBTreeMap::new();

	for Row in Rows {
		if matches!(
			Row.Body.Kind.as_str(),
			"Validator" | "DerivationGate" | "Check"
		) {
			Names.insert(Row.Body.Subject.clone(), true);
		}
	}

	let mut Out: Vec<String> = Vec::new();

	for (Kind, Subject, Anchor) in Anchors {
		if !Anchor.trim().is_empty() && !Names.contains_key(*Anchor) {
			Out.push(format!(
				"{Kind} `{Subject}` gate `{Anchor}` is unresolved"
			));
		}
	}

	Out
}

/// Resolves every generator and derivation gate anchor to a validator,
/// derivation gate or bounded check claim.
pub fn Unresolved_Anchors() -> Vec<String> {
	let mut Anchors: Vec<(&str, &str, &str)> = Vec::new();

	for Row in ::GeneratorRegistry::Generator::Generators::Fn() {
		Anchors.push(("generator", Row.ID, Row.Gate));
	}

	for Row in ::GeneratorRegistry::Derivation::Derivations::Fn() {
		Anchors.push(("derivation", Row.ID, Row.Ledger.Gate));
	}

	Unresolved_Anchor_Rows(&Rows(), &Anchors)
}

/// Validates claims and anchors together; refuses duplicate claims and
/// unresolved gate anchors.
pub fn Validate_All() -> Result<(), String> {
	Validate()?;

	let Unresolved = Unresolved_Anchors();

	if !Unresolved.is_empty() {
		return Err(Unresolved.join("; "));
	}

	Ok(())
}

use bbtree::unsync::BBTreeMap;
