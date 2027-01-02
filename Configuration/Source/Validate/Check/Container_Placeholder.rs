//! # Validate::Check::Container_Placeholder: Placeholder typed-hole state gates
//!
//! ## Contract
//!
//! - Canonical owner: the domain-neutral Substrate Carrier/Container core
//!   defines `Placeholder<Container, Notice>` = `Container<PlaceholderKind>`,
//!   the closed `PlaceholderState` (`Reserved`, `Planned`, `Missing`, `Stub`,
//!   `Unresolved`, `Deferred`, `FallbackOnly`, `Resolved`) and
//!   `PlaceholderFields` (`Slot`, `Expected`, `ExpectedContainer`, `State`,
//!   `Resolution`, `Fallback`, `Required`, `Cardinality`, `Constraints`,
//!   `Origin`, `Provenance`); `Common::Notice` re-exports them.
//! - `Check_Placeholder_Rows` enforces the Placeholder laws: a closed state; a
//!   non-empty slot; a Placeholder is never a Link (`Link_Target` must be
//!   empty); `Required` placeholders declare `Expected` and
//!   `ExpectedContainer`; `Resolved` declares `Resolution`; `FallbackOnly`
//!   declares `Fallback`; `Missing`, `Stub` and `Unresolved` count as
//!   unresolved and must stay within the explicit unresolved allowance (zero
//!   for completed scopes).
//! - Legacy `NoticeGap` is not a Placeholder owner; the one-owner validator
//!   rejects parallel gap/placeholder roots.
//! - Closed states come from the canonical `PlaceholderState::Enum::ALL` family
//!   and the typed `PlaceholderFields::Struct` slots are proven at compile
//!   time; no lexical enum-label or field-token scan exists.
//! - Registered in `Validate/Check.rs` and `Registry::Validators::Fn`; covered by
//!   the generated VerificationMatrix coverage row `container-placeholder`;
//!   negative controls live in the module tests.
//!
//! ## Limits
//!
//! - Static source scan of the canonical owner plus pure typed placeholder-row
//!   algebra; no compile, regeneration or runtime probe.

/// Canonical directories scanned for the Placeholder owner.
const Canonical_Roots: &[&str] =
	&["Substrate", "Element/Common/Configuration/Source"];

/// Required canonical Placeholder symbols.
pub const Required_Symbols: &[&str] = &[
	"Placeholder",
	"PlaceholderKind",
	"PlaceholderState",
	"PlaceholderFields",
];

/// States counted as unresolved holes by the gate.
const Unresolved_States: &[&str] = &["Missing", "Stub", "Unresolved"];

/// One Placeholder row in Container units.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaceholderRow {
	/// Slot position the placeholder fills.
	pub Slot: String,

	/// Closed `PlaceholderState` label.
	pub State: &'static str,

	/// Whether the slot is required to resolve.
	pub Required: bool,

	/// Expected entity label.
	pub Expected: String,

	/// Expected container label.
	pub ExpectedContainer: String,

	/// Resolution entity id when resolved.
	pub Resolution: String,

	/// Fallback decision when `FallbackOnly`.
	pub Fallback: String,

	/// Link target; must be empty because a Placeholder is not a Link.
	pub Link_Target: String,
}

/// Enforces the Placeholder state laws over typed rows.
pub fn Check_Placeholder_Rows(
	Rows: &[PlaceholderRow],

	Unresolved_Allowance: u64,
) -> Vec<String> {
	let mut Errors: Vec<String> = Vec::new();

	let mut Unresolved: u64 = 0;

	for Row in Rows {
		if Row.Slot.trim().is_empty() {
			Errors.push(String::from(
				"container-placeholder: Placeholder row has an empty Slot",
			));
		}

		if !PlaceholderState::Enum::ALL
			.iter()
			.any(|Each| Each.As_Str() == Row.State)
		{
			Errors.push(format!(
				"container-placeholder: `{}` state `{}` is not a closed PlaceholderState",
				Row.Slot, Row.State
			));

			continue;
		}

		if !Row.Link_Target.trim().is_empty() {
			Errors.push(format!(
				"container-placeholder: `{}` carries Link target `{}`; a Placeholder is not a Link",

				Row.Slot, Row.Link_Target
			));
		}

		if Row.Required
			&& (Row.Expected.trim().is_empty()
				|| Row.ExpectedContainer.trim().is_empty())
		{
			Errors.push(format!(
				"container-placeholder: required `{}` must declare Expected and ExpectedContainer",

				Row.Slot
			));
		}

		if Row.State == "Resolved" && Row.Resolution.trim().is_empty() {
			Errors.push(format!(
				"container-placeholder: `{}` is Resolved without a Resolution entity",
				Row.Slot
			));
		}

		if Row.State == "FallbackOnly" && Row.Fallback.trim().is_empty() {
			Errors.push(format!(
				"container-placeholder: `{}` is FallbackOnly without a Fallback decision",
				Row.Slot
			));
		}

		if Unresolved_States.contains(&Row.State) {
			Unresolved += 1;
		}
	}

	if Unresolved > Unresolved_Allowance {
		Errors.push(format!(
			"container-placeholder: {Unresolved} unresolved Placeholder row(s) exceed the allowance of {Unresolved_Allowance}"
		));
	}

	Errors
}

/// One realized Link row for the absence law (L7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkTargetRow {
	/// Source EntityID.
	pub Source: String,

	/// Target EntityID; must resolve and must not be empty.
	pub Target: String,

	/// Closed relation label.
	pub Relation: String,
}

/// Enforces the absence law (L7): links resolve to existing EntityIDs and never
/// have a null target.
pub fn Check_Absence_Rows(
	Rows: &[LinkTargetRow],

	Known: &[&str],
) -> Vec<String> {
	let mut Errors: Vec<String> = Vec::new();

	for Row in Rows {
		if Row.Source.trim().is_empty() {
			Errors.push(String::from(
				"container-placeholder: a Link needs a non-empty Source",
			));
		}

		if Row.Relation.trim().is_empty() {
			Errors.push(format!(
				"container-placeholder: Link from `{}` needs a non-empty Relation",
				Row.Source
			));
		}

		if Row.Target.trim().is_empty() {
			Errors.push(format!(
				"container-placeholder: Link from `{}` has a null Target (absence law L7)",
				Row.Source
			));
		} else if !Known.contains(&Row.Target.as_str()) {
			Errors.push(format!(
				"container-placeholder: Link from `{}` targets `{}` which is not an existing EntityID (absence law L7)",

				Row.Source, Row.Target
			));
		}
	}

	Errors
}

/// Runs the Placeholder state gates over the canonical Placeholder owner.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("container-placeholder");

	let Filter = |Relative: &str| {
		!Is_Test_Path(Relative)
			&& (Relative.contains("Carrier")
				|| Relative.contains("Container")
				|| Relative.contains("Ontology")
				|| Relative.contains("Notice")
				|| Relative.contains("Placeholder"))
	};

	let Files = match Read_Tree(&Root, Canonical_Roots, &Filter) {
		Ok(Files) => Files,

		Err(Why) => {
			Out.Error("readable", &Why);

			return Out;
		},
	};

	let mut Rows: Vec<PlaceholderRow> = Vec::new();

	for Symbol in Required_Symbols {
		let Owners = Owners_Of(&Files, Symbol);

		let Reexported = Any_Reexports(&Files, Symbol);

		if Owners.is_empty() {
			Rows.push(PlaceholderRow {
				Slot: (*Symbol).to_string(),
				State: "Missing",
				Required: true,
				Expected: (*Symbol).to_string(),
				ExpectedContainer: String::from("Container"),
				Resolution: String::new(),
				Fallback: String::new(),
				Link_Target: String::new(),
			});
		} else if !Reexported {
			Rows.push(PlaceholderRow {
				Slot: (*Symbol).to_string(),
				State: "Stub",
				Required: true,
				Expected: (*Symbol).to_string(),
				ExpectedContainer: String::from("Container"),
				Resolution: String::new(),
				Fallback: String::new(),
				Link_Target: String::new(),
			});
		} else {
			Rows.push(PlaceholderRow {
				Slot: (*Symbol).to_string(),
				State: "Resolved",
				Required: true,
				Expected: (*Symbol).to_string(),
				ExpectedContainer: String::from("Container"),
				Resolution: Owners.join(", "),
				Fallback: String::new(),
				Link_Target: String::new(),
			});
		}
	}

	let States_Closed = PlaceholderState::Enum::ALL.iter().all(|State| {
		PlaceholderState::Enum::From_Str(State.As_Str()) == Some(*State)
	});

	if !States_Closed {
		Out.Error(
			"closed-state",
			"every closed PlaceholderState must round-trip its canonical label",
		);
	}

	let Typed = PlaceholderFields::Struct::default();

	let _ = (
		&Typed.Slot,
		&Typed.Expected,
		&Typed.ExpectedContainer,
		&Typed.State,
		&Typed.Resolution,
		&Typed.Fallback,
		&Typed.Required,
		&Typed.Cardinality,
		&Typed.Constraints,
		&Typed.Origin,
		&Typed.Provenance,
	);

	for Symbol in ["LinkRow", "RelationRow", "ContainerGraph"] {
		if Owners_Of(&Files, Symbol).is_empty() {
			Out.Error(
				"absence-law",
				&format!("canonical Link owner symbol `{Symbol}` is missing"),
			);
		}
	}

	let Errors = Check_Placeholder_Rows(&Rows, 0);

	if Errors.is_empty() {
		Out.Pass(
			"placeholder-state",

			&format!(
				"{} Placeholder Containers resolve to the canonical owner; closed states, Required/Expected, Resolution and Fallback laws hold",

				Rows.len()
			),
		);
	} else {
		for Error in Errors {
			Out.Error("placeholder-state", &Error);
		}
	}

	Out
}

#[cfg(test)]
mod Test {
	use super::*;

	fn Row(Slot: &str, State: &'static str) -> PlaceholderRow {
		PlaceholderRow {
			Slot: Slot.to_string(),

			State,

			Required: true,

			Expected: String::from("Expected"),

			ExpectedContainer: String::from("Container"),

			Resolution: String::from("Entity:1"),

			Fallback: String::from("OwnedDecision"),

			Link_Target: String::new(),
		}
	}

	#[test]
	fn NegativeControlRejectsNullAndUnresolvedLinkTargets() {
		let Known = ["Entity:A", "Entity:B"];

		let Good = vec![LinkTargetRow {
			Source: String::from("Entity:A"),

			Target: String::from("Entity:B"),

			Relation: String::from("Contains"),
		}];

		assert!(Check_Absence_Rows(&Good, &Known).is_empty());

		let Null = vec![LinkTargetRow {
			Source: String::from("Entity:A"),

			Target: String::new(),

			Relation: String::from("Contains"),
		}];

		assert!(!Check_Absence_Rows(&Null, &Known).is_empty());

		let Unresolved = vec![LinkTargetRow {
			Source: String::from("Entity:A"),

			Target: String::from("Entity:Missing"),

			Relation: String::from("Contains"),
		}];

		assert!(!Check_Absence_Rows(&Unresolved, &Known).is_empty());

		let No_Source = vec![LinkTargetRow {
			Source: String::new(),

			Target: String::from("Entity:B"),

			Relation: String::from("Contains"),
		}];

		assert!(!Check_Absence_Rows(&No_Source, &Known).is_empty());
	}

	#[test]
	fn NegativeControlRejectsInvalidPlaceholderRows() {
		let Good = vec![
			Row("Body", "Resolved"),
			Row("Member", "Planned"),
			Row("Fallback", "FallbackOnly"),
		];

		assert!(Check_Placeholder_Rows(&Good, 0).is_empty());

		let mut No_Resolution = Good.clone();

		No_Resolution[0].Resolution.clear();

		assert!(!Check_Placeholder_Rows(&No_Resolution, 0).is_empty());

		let mut No_Expected = Good.clone();

		No_Expected[1].Expected.clear();

		assert!(!Check_Placeholder_Rows(&No_Expected, 0).is_empty());

		let mut No_Fallback = Good.clone();

		No_Fallback[2].Fallback.clear();

		assert!(!Check_Placeholder_Rows(&No_Fallback, 0).is_empty());

		let mut As_Link = Good.clone();

		As_Link[0].Link_Target = String::from("Entity:2");

		assert!(!Check_Placeholder_Rows(&As_Link, 0).is_empty());

		let Open_State = vec![Row("Body", "Invented")];

		assert!(!Check_Placeholder_Rows(&Open_State, 0).is_empty());

		let Unresolved = vec![Row("Body", "Missing"), Row("Slot", "Stub")];

		assert!(!Check_Placeholder_Rows(&Unresolved, 0).is_empty());

		assert!(Check_Placeholder_Rows(&Unresolved, 2).is_empty());
	}
}

use ::ValidateModel::{Options, Report};
use Common::Notice::{PlaceholderFields, PlaceholderState};

use super::Container_Scan::{
	Any_Reexports,
	Is_Test_Path,
	Owners_Of,
	Read_Tree,
};
