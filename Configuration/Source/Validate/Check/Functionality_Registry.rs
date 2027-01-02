//! # Validate::Check::Functionality_Registry: Functionality Catalog/Validate/Measure and claim-anchor gates
//!
//! ## Contract
//!
//! - Canonical owner: `Maintain::Functionality::{Catalog, Validate, Measure}`
//!   and `Maintain::Functionality::Claims::{Validate_All, Validate_Claim_Rows,
//!   Unresolved_Anchor_Rows}` over `Carrier::FunctionalityModel`
//!   (`Functionality = Container<FunctionalityKind>`, `FunctionalityRegistry =
//!   Container<FunctionalityRegistryKind>`, closed
//!   `FunctionalityFamily`/`FunctionalityPlane`/`FunctionalityPrimitive`/
//!   `FunctionalityGeneration`).
//! - Fails closed on: duplicate functionality IDs, empty
//!   ID/name/owner/source/capability, closed family/plane/primitive label
//!   drift, rows in `Missing`/`Stub`/`FallbackOnly` state without an explicit
//!   `Placeholder` Container, orphan or mismatched placeholders, missing
//!   evidence anchors, duplicate `(Kind, Subject)` claims and unresolved
//!   generator/derivation gate anchors.
//! - Emits and asserts the procedural contract coverage
//!   (`Carrier::Contract_Law_Rows`, `Contract_Coverage`,
//!   `Contract_Law_Coverage`): closed-family round-trip rows derived from
//!   `Define_Closed_Module!` metadata across core Carrier, Ontology and
//!   Functionality families, FunctionalityRegistry→TypeRegistry descriptor
//!   projection, absence, measurement additivity and coverage monotonicity;
//!   incomplete required contract law coverage fails closed.
//! - Reports the Container single-unit measurement (`Count`, `Weight`,
//!   `Coverage`, `Fulfillment`, `Support_Score`, `Disabled`) from
//!   `Functionality::Measure()`; every quantity is
//!   `ContainerCount`/`ContainerRatio`/`ContainerScore` and the ratio
//!   denominators equal the measured Container count.
//! - Covers the persisted `Store::Derived::Kind::FunctionalityRegistry`
//!   projection owned by `Derivation::Functionality`: the declared v2 schema
//!   (`Producer Maintain.Functionality`, canonical slot set and descriptors),
//!   every canonical derived row (schema, row, typed rebuild, duplicate key,
//!   `Codec` encode/decode round trip), the row-count equality with
//!   `Functionality::Catalog`, and, when `Target/Knowledge.redb` exists,
//!   equality of the persisted rows with the fresh derivation (publish
//!   idempotence is exercised by the Store `Derived` test and by the
//!   write-if-changed `Publish_Rows` owner).
//! - Registered in `Validate/Check.rs` and `Registry::Validators::Fn` as
//!   `functionality-registry`; the Gate row `FunctionalityRegistryCheck` in
//!   `Registry::Derivation::Gates::Fn` runs `Gate`, so the validator is
//!   reachable from `Maintain Validate` and `Gate::Fn`.
//!
//! ## Limits
//!
//! - Static projection over Maintain owner tables plus pure typed row algebra;
//!   no compile, regeneration or runtime probe.

/// Closed functionality family labels (must equal `FunctionalityFamily::ALL`).
pub const Closed_Families: &[&str] = &[
	"Command",
	"Query",
	"Handler",
	"Provider",
	"Service",
	"Effect",
	"State",
	"View",
	"Renderer",
	"Compiler",
	"Scheduler",
	"Transport",
	"Validator",
	"Generator",
	"Test",
	"Tooling",
	"Build",
	"Projection",
	"Store",
	"Resolver",
	"Channel",
	"Policy",
	"Extension",
	"Agency",
	"Workbench",
	"Component",
	"Format",
	"Documentation",
];

/// Closed functionality plane labels (must equal `FunctionalityPlane::ALL`).
pub const Closed_Planes: &[&str] =
	&["Build", "Product", "Crate", "Element", "Substrate"];

/// Closed functionality primitive labels (must equal
/// `FunctionalityPrimitive::ALL`).
pub const Closed_Primitives: &[&str] = &[
	"Container",
	"Link",
	"Facet",
	"Channel",
	"Placeholder",
	"Atom",
	"Measurement",
	"Queue",
	"Lane",
	"Scheduler",
	"Cache",
	"Store",
	"Validator",
	"Gate",
	"Generator",
	"Projector",
	"Resolver",
	"Cursor",
	"Router",
	"Dispatcher",
];

/// Expected entity label of a Functionality Placeholder Container.
pub const Placeholder_Expected: &str = "Functionality";

/// Expected owning Container of a Functionality Placeholder Container.
pub const Placeholder_Expected_Container: &str = "FunctionalityRegistry";

/// Placeholder state required for one Functionality lifecycle state, or `None`
/// when implemented.
pub fn Placeholder_State(State: NoticeStatus::Enum) -> Option<&'static str> {
	match State {
		NoticeStatus::Enum::Missing => Some("Missing"),

		NoticeStatus::Enum::Stub => Some("Stub"),

		NoticeStatus::Enum::FallbackOnly => Some("FallbackOnly"),

		_ => None,
	}
}

/// Builds the explicit Placeholder Containers for functionality rows in
/// Missing/Stub/FallbackOnly states.
pub fn Placeholders(Rows: &[Functionality]) -> Vec<Placeholder> {
	let mut Out: Vec<Placeholder> = Vec::new();

	for Row in Rows {
		let Some(Required_State) = Placeholder_State(Row.Body.State) else {
			continue;
		};

		let Some(State) = PlaceholderState::From_Str(Required_State) else {
			continue;
		};

		let Fallback = match Row.Body.State {
			NoticeStatus::Enum::FallbackOnly => Row.Body.Source.clone(),

			_ => String::new(),
		};

		let Body = PlaceholderFields::Struct {
			Slot: Row.Body.ID.clone(),

			Expected: String::from(Placeholder_Expected),

			ExpectedContainer: String::from(Placeholder_Expected_Container),

			State,

			Resolution: String::new(),

			Fallback,

			Required: true,

			Cardinality: String::from("1"),

			Constraints: String::new(),

			Origin: Default::default(),

			Provenance: Row.Body.Source.clone(),
		};

		Out.push(Placeholder::From_Body(
			format!("Placeholder:{}", Row.Body.ID),
			Body,
		));
	}

	Out
}

/// Refuses a label outside a closed family label set.
pub fn Label_Error(
	Label: &str,

	Field: &str,

	Closed: &[&str],
) -> Option<String> {
	match Closed.contains(&Label) {
		true => None,

		false => {
			Some(format!(
				"functionality-registry: {Field} label `{Label}` is outside the closed set"
			))
		},
	}
}

/// Verifies the closed family/plane/primitive label sets round-trip against the
/// canonical enums.
pub fn Check_Closed_Labels() -> Vec<String> {
	let mut Errors: Vec<String> = Vec::new();

	let Families: Vec<&str> =
		FunctionalityFamily::ALL.iter().map(|Each| Each.As_Str()).collect();

	let Planes: Vec<&str> =
		FunctionalityPlane::ALL.iter().map(|Each| Each.As_Str()).collect();

	let Primitives: Vec<&str> =
		FunctionalityPrimitive::ALL.iter().map(|Each| Each.As_Str()).collect();

	if Families.as_slice() != Closed_Families {
		Errors.push(String::from(
			"functionality-registry: FunctionalityFamily closed labels drifted from the gate contract",
		));
	}

	if Planes.as_slice() != Closed_Planes {
		Errors.push(String::from(
			"functionality-registry: FunctionalityPlane closed labels drifted from the gate contract",
		));
	}

	if Primitives.as_slice() != Closed_Primitives {
		Errors.push(String::from(
			"functionality-registry: FunctionalityPrimitive closed labels drifted from the gate contract",
		));
	}

	for Label in Closed_Families {
		if FunctionalityFamily::From_Str(Label).is_none() {
			Errors.push(format!(
				"functionality-registry: family label `{Label}` does not parse through FunctionalityFamily::From_Str"
			));
		}
	}

	for Label in Closed_Planes {
		if FunctionalityPlane::From_Str(Label).is_none() {
			Errors.push(format!(
				"functionality-registry: plane label `{Label}` does not parse through FunctionalityPlane::From_Str"
			));
		}
	}

	for Label in Closed_Primitives {
		if FunctionalityPrimitive::From_Str(Label).is_none() {
			Errors.push(format!(
				"functionality-registry: primitive label `{Label}` does not parse through FunctionalityPrimitive::From_Str"
			));
		}
	}

	Errors
}

/// Enforces duplicate IDs, required fields, closed labels, evidence anchors and
/// Placeholder coverage.
pub fn Check_Functionality_Rows(
	Rows: &[Functionality],

	Placeholders: &[Placeholder],
) -> Vec<String> {
	let mut Errors: Vec<String> = Vec::new();

	let mut Seen: BBTreeMap<String, ()> = BBTreeMap::new();

	for Row in Rows {
		if let Err(Why) = Row.Validate() {
			Errors.push(format!("functionality-registry: {Why}"));
		}

		if Seen.insert(Row.Body.ID.clone(), ()).is_some() {
			Errors.push(format!(
				"functionality-registry: duplicate functionality id `{}`",
				Row.Body.ID
			));
		}

		if Row.Body.Evidence.trim().is_empty() {
			Errors.push(format!(
				"functionality-registry: `{}` has no evidence anchor",
				Row.Body.ID
			));
		}

		for (Label, Field, Closed) in [
			(Row.Body.Family.As_Str(), "family", Closed_Families),
			(Row.Body.Plane.As_Str(), "plane", Closed_Planes),
			(Row.Body.Primitive.As_Str(), "primitive", Closed_Primitives),
		] {
			if let Some(Error) = Label_Error(Label, Field, Closed) {
				Errors.push(format!("{Error} on `{}`", Row.Body.ID));
			}
		}

		let Some(Required_State) = Placeholder_State(Row.Body.State) else {
			continue;
		};

		let Matching =
			Placeholders.iter().find(|Each| Each.Body.Slot == Row.Body.ID);

		let Some(Placeholder) = Matching else {
			Errors.push(format!(
				"functionality-registry: `{}` state `{}` is not represented as an explicit Placeholder Container",

				Row.Body.ID,

				Row.Body.State.As_Str(),
			));

			continue;
		};

		if Placeholder.Body.State.As_Str() != Required_State {
			Errors.push(format!(
				"functionality-registry: `{}` Placeholder state `{}` does not match row state `{}`",

				Row.Body.ID,

				Placeholder.Body.State.As_Str(),

				Row.Body.State.As_Str(),
			));
		}

		if Placeholder.Body.Expected != Placeholder_Expected
			|| Placeholder.Body.ExpectedContainer
				!= Placeholder_Expected_Container
			|| !Placeholder.Body.Required
		{
			Errors.push(format!(
				"functionality-registry: `{}` Placeholder must be Required for `{Placeholder_Expected}` in `{Placeholder_Expected_Container}`",

				Row.Body.ID,
			));
		}
	}

	for Placeholder in Placeholders {
		if let Err(Why) = Placeholder.Validate() {
			Errors.push(format!("functionality-registry: {Why}"));
		}

		let Slot = Placeholder.Body.Slot.as_str();

		let Owner = Rows.iter().find(|Each| Each.Body.ID == Slot);

		match Owner {
			Some(Row) => {
				if Placeholder_State(Row.Body.State).is_none() {
					Errors.push(format!(
						"functionality-registry: orphan Placeholder for implemented row `{Slot}`"
					));
				}
			},

			None => Errors.push(format!(
				"functionality-registry: orphan Placeholder `{Slot}` has no functionality row"
			)),
		}
	}

	Errors
}

/// Validates the canonical FunctionalityRegistry derived rows and declaration.
pub fn Check_Derived_Rows(
	Rows: &[Store::Derived::Row::DerivedRowType],
) -> Vec<String> {
	let mut Errors: Vec<String> = Vec::new();

	let Kind = Store::Derived::Kind::DerivedKindEnum::FunctionalityRegistry;

	let Declaration = Store::Derived::Schema::For::Fn(Kind);

	if Declaration.Producer != "Maintain.Functionality" {
		Errors.push(format!(
			"functionality-registry: derived declaration producer `{}` is not `Maintain.Functionality`",

			Declaration.Producer
		));
	}

	if Declaration.Version < 2 {
		Errors.push(format!(
			"functionality-registry: derived declaration version {} is behind canonical slot v2",

			Declaration.Version
		));
	}

	let Slots = Store::Derived::Schema::All::Slot_Set(Kind);

	for Required in [
		Slot::Enum::Identity,
		Slot::Enum::Body,
		Slot::Enum::Status,
		Slot::Enum::Origin,
	] {
		if !Slots.contains(&Required) {
			Errors.push(format!(
				"functionality-registry: derived declaration slot set omits {Required:?}"
			));
		}
	}

	if Declaration.Slot_Descriptors().is_empty() {
		Errors.push(String::from(
			"functionality-registry: derived declaration declares no slot descriptors",
		));
	}

	let mut Seen: BBTreeMap<String, ()> = BBTreeMap::new();

	for Row in Rows {
		if Row.Kind != Kind {
			Errors.push(format!(
				"functionality-registry: derived row `{}` belongs to kind `{}`",
				Row.Key,
				Row.Kind.Name()
			));
		}

		if let Err(Why) = Row.Validate() {
			Errors.push(format!(
				"functionality-registry: derived row `{}`: {Why}",
				Row.Key
			));
		}

		if let Err(Why) = Store::Derived::Schema::Validate::Fn(Row) {
			Errors.push(format!(
				"functionality-registry: derived row `{}` schema: {Why}",
				Row.Key
			));
		}

		if let Err(Why) =
			crate::Derivation::Functionality::Functionality_From_Row(Row)
		{
			Errors.push(format!(
				"functionality-registry: derived row `{}`: {Why}",
				Row.Key
			));
		}

		if Seen.insert(Row.Key.clone(), ()).is_some() {
			Errors.push(format!(
				"functionality-registry: duplicate derived row key `{}`",
				Row.Key
			));
		}

		match Store::Derived::Codec::Encode(Row) {
			Ok(Encoded) => match Store::Derived::Codec::Decode(&Encoded) {
				Ok(Decoded) if Decoded == *Row => {},

				Ok(_) => Errors.push(format!(
					"functionality-registry: derived row `{}` does not round-trip through the row codec",

					Row.Key
				)),

				Err(Why) => Errors.push(format!(
					"functionality-registry: derived row `{}` decode: {Why}",

					Row.Key
				)),
			},

			Err(Why) => Errors.push(format!(
				"functionality-registry: derived row `{}` encode: {Why}",

				Row.Key
			)),
		}
	}

	Errors
}

/// Compares persisted FunctionalityRegistry derived rows with the fresh
/// derivation rows.
pub fn Check_Persisted_Rows(
	Store_Path: &Path,

	Expected: &[Store::Derived::Row::DerivedRowType],
) -> Vec<String> {
	match Store::Derived::Read::Fn(
		Store_Path,
		Store::Derived::Kind::DerivedKindEnum::FunctionalityRegistry,
	) {
		Ok(Stored) => {
			let mut Missing: Vec<String> = Vec::new();

			let mut Mutated: Vec<String> = Vec::new();

			for Row in Expected {
				match Stored.iter().find(|Each| Each.Key == Row.Key) {
					None => Missing.push(Row.Key.clone()),

					Some(Stored_Row) if Stored_Row != Row => {
						Mutated.push(Row.Key.clone())
					},

					Some(_) => {},
				}
			}

			let Extra: Vec<String> = Stored
				.iter()
				.filter(|Row| !Expected.iter().any(|Each| Each.Key == Row.Key))
				.map(|Row| Row.Key.clone())
				.collect();

			if Missing.is_empty() && Mutated.is_empty() && Extra.is_empty() {
				Vec::new()
			} else {
				vec![format!(
					"functionality-registry: persisted derived rows differ from the fresh derivation (missing={Missing:?}, extra={Extra:?}, mutated={Mutated:?})"
				)]
			}
		},

		Err(Why) => {
			vec![format!(
				"functionality-registry: persisted derived rows: {Why}"
			)]
		},
	}
}

/// Runs the Functionality Catalog/Validate/Measure and claim-anchor gates.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("functionality-registry");

	let Registry = match crate::Functionality::Catalog() {
		Ok(Registry) => Registry,

		Err(Why) => {
			Out.Error("functionality-catalog", &Why);

			return Out;
		},
	};

	let Rows: Vec<Functionality> =
		Registry.Rows().into_iter().cloned().collect();

	let Placeholders = Placeholders(&Rows);

	let mut Errors: Vec<String> = Vec::new();

	Errors.extend(Check_Closed_Labels());

	let Contract = std::panic::catch_unwind(|| {
		(
			Common::Notice::Contract_Law_Rows(),
			Common::Notice::Contract_Coverage(),
			Common::Notice::Contract_Law_Coverage(),
		)
	});

	match Contract {
		Ok((Contract_Rows, Coverage, Law_Coverage)) => {
			for Violation in Common::Notice::Evaluate_Law_Rows(&Contract_Rows) {
				Errors.push(format!(
					"functionality-registry: contract law: {Violation}"
				));
			}

			match Coverage {
				Ok(Coverage) => {
					if let Err(Why) = Coverage.Validate() {
						Errors.push(format!(
							"functionality-registry: contract coverage: {Why}"
						));
					} else if Coverage.Body.Ratio.Numerator
						!= Coverage.Body.Ratio.Denominator
					{
						Errors.push(format!(
							"functionality-registry: contract coverage {}/{} is incomplete",
							Coverage.Body.Ratio.Numerator,
							Coverage.Body.Ratio.Denominator
						));
					}
				},

				Err(Why) => {
					Errors.push(format!(
						"functionality-registry: contract coverage: {Why}"
					))
				},
			}

			match Law_Coverage {
				Ok(Law_Coverage) => {
					if let Err(Why) = Law_Coverage.Validate() {
						Errors.push(format!(
							"functionality-registry: contract law coverage: {Why}"
						));
					}
				},

				Err(Why) => {
					Errors.push(format!(
						"functionality-registry: contract law coverage: {Why}"
					))
				},
			}
		},

		Err(_) => {
			Errors.push(String::from(
				"functionality-registry: contract coverage evaluation panicked",
			))
		},
	}

	Errors.extend(Check_Functionality_Rows(&Rows, &Placeholders));

	match crate::Derivation::Functionality::Rows() {
		Ok(Derived_Rows) => {
			if Derived_Rows.len() != Rows.len() {
				Errors.push(format!(
					"functionality-registry: {} derived rows do not equal the {} catalog rows",
					Derived_Rows.len(),
					Rows.len()
				));
			}

			Errors.extend(Check_Derived_Rows(&Derived_Rows));

			let Store_Path =
				Root.join(Common::Profile::Layout::Build::StoreFile::Const);

			if Store_Path.is_file() {
				Errors.extend(Check_Persisted_Rows(&Store_Path, &Derived_Rows));
			}
		},

		Err(Why) => {
			Errors.push(format!("functionality-registry: derived rows: {Why}"))
		},
	}

	if let Err(Why) = crate::Functionality::Validate() {
		Errors.push(format!("functionality-registry: validate: {Why}"));
	}

	if let Err(Why) = crate::Functionality::Claims::Validate_All() {
		Errors.push(format!("functionality-registry: claims: {Why}"));
	}

	let Measured = crate::Functionality::Measure();

	if let Err(Why) = Measured.Validate() {
		Errors.push(format!("functionality-registry: measurement: {Why}"));
	}

	let Expected_Count = ContainerCount::New(Rows.len() as u64);

	if Measured.Count != Expected_Count {
		Errors.push(format!(
			"functionality-registry: measured count {} does not equal the {} Catalog rows",

			Measured.Count, Expected_Count
		));
	}

	if Measured.Coverage.Denominator != Measured.Count
		|| Measured.Fulfillment.Denominator != Measured.Count
	{
		Errors.push(format!(
			"functionality-registry: Coverage/Fulfillment ratios must use the measured count {} as denominator",

			Measured.Count
		));
	}

	if Errors.is_empty() {
		Out.Pass(
			"functionality-registry",

			&format!(
				"functionality registry holds {} Container rows; claims and anchors resolve; measurement count={} weight={} coverage={}/{} fulfillment={}/{} support={} disabled={}",

				Rows.len(),

				Measured.Count,

				Measured.Weight,

				Measured.Coverage.Numerator,

				Measured.Coverage.Denominator,

				Measured.Fulfillment.Numerator,

				Measured.Fulfillment.Denominator,

				Measured.Support_Score,

				Measured.Disabled,
			),
		);
	} else {
		for Error in Errors {
			Out.Error("functionality-registry", &Error);
		}
	}

	Out
}

/// Gate form: runs only this validator and fails on the first Error row.
pub fn Gate(Root: &std::path::Path) -> Result<(), String> {
	let Options = ::ValidateModel::Options::ValidateModelOptionsRow {
		Root: Some(Root.to_path_buf()),

		Only: Some(vec![String::from("functionality-registry")]),
		..::ValidateModel::Options::ValidateModelOptionsRow::default()
	};

	let Report = crate::Validate::Run_Gated(&Options);

	let Errors: Vec<String> = Report
		.Results
		.iter()
		.filter(|Each| Each.Level == ::ValidateModel::Report::Level::Error)
		.map(|Each| format!("{}: {}", Each.Check, Each.Detail))
		.collect();

	match Errors.is_empty() {
		true => Ok(()),

		false => {
			Err(format!(
				"functionality-registry: {} problem(s): {}",
				Errors.len(),
				Errors.join("; ")
			))
		},
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	fn Row(ID: &str) -> Functionality {
		let mut Row = Functionality::New(
			ID,
			ID,
			FunctionalityFamily::Enum::Validator,
			FunctionalityPlane::Enum::Build,
			"Maintain",
			"Element/Maintain/Configuration/Source/Registry/Validators.rs",
		);

		Row.Body.Evidence = String::from("registry-anchor");

		Row
	}

	fn Claim(Kind: &str, Subject: &str) -> Claim {
		Claim::From_Body(
			format!("Claim:{Kind}:{Subject}"),
			ClaimFields {
				ID: format!("Claim:{Kind}:{Subject}"),
				Kind: Kind.to_string(),
				Owner: String::from("Maintain"),
				Subject: Subject.to_string(),
				Anchor: String::from("anchor"),
			},
		)
	}

	#[test]
	fn NegativeControlRejectsDuplicateEmptyUnanchoredAndPlaceholderRows() {
		let Good = vec![Row("Functionality:A"), Row("Functionality:B")];

		assert!(
			Check_Functionality_Rows(&Good, &Placeholders(&Good)).is_empty()
		);

		let Duplicate = vec![Row("Functionality:A"), Row("Functionality:A")];

		assert!(
			!Check_Functionality_Rows(&Duplicate, &Placeholders(&Duplicate))
				.is_empty()
		);

		let mut Empty_Owner = Row("Functionality:A");

		Empty_Owner.Body.Owner.clear();

		assert!(!Check_Functionality_Rows(&[Empty_Owner], &[]).is_empty());

		let mut Empty_Source = Row("Functionality:A");

		Empty_Source.Body.Source.clear();

		assert!(!Check_Functionality_Rows(&[Empty_Source], &[]).is_empty());

		let mut Empty_Name = Row("Functionality:A");

		Empty_Name.Body.Name.clear();

		assert!(!Check_Functionality_Rows(&[Empty_Name], &[]).is_empty());

		let mut Empty_Capabilities = Row("Functionality:A");

		Empty_Capabilities.Body.Capabilities.clear();

		assert!(
			!Check_Functionality_Rows(&[Empty_Capabilities], &[]).is_empty()
		);

		let mut Empty_Evidence = Row("Functionality:A");

		Empty_Evidence.Body.Evidence.clear();

		assert!(!Check_Functionality_Rows(&[Empty_Evidence], &[]).is_empty());

		let mut Missing = Row("Functionality:Missing");

		Missing.Body.State = NoticeStatus::Enum::Missing;

		assert!(!Check_Functionality_Rows(&[Missing.clone()], &[]).is_empty());

		assert!(
			Check_Functionality_Rows(
				&[Missing.clone()],
				&Placeholders(&[Missing.clone()])
			)
			.is_empty()
		);

		let mut Wrong = Placeholders(&[Missing.clone()]);

		Wrong[0].Body.State = PlaceholderState::Enum::Stub;

		assert!(
			!Check_Functionality_Rows(&[Missing.clone()], &Wrong).is_empty()
		);

		let Orphan = Placeholders(&[Missing]);

		assert!(!Check_Functionality_Rows(&Good, &Orphan).is_empty());
	}

	#[test]
	fn NegativeControlRejectsDuplicateClaimsAndUnresolvedAnchors() {
		let Distinct = vec![Claim("Validator", "A"), Claim("Check", "A")];

		assert!(
			crate::Functionality::Claims::Validate_Claim_Rows(&Distinct)
				.is_ok()
		);

		let Duplicate = vec![Claim("Validator", "A"), Claim("Validator", "A")];

		assert!(
			crate::Functionality::Claims::Validate_Claim_Rows(&Duplicate)
				.is_err()
		);

		assert!(
			crate::Functionality::Claims::Unresolved_Anchor_Rows(
				&Distinct,
				&[("generator", "G", "A")],
			)
			.is_empty()
		);

		assert!(
			!crate::Functionality::Claims::Unresolved_Anchor_Rows(
				&Distinct,
				&[("generator", "G", "MissingGate")],
			)
			.is_empty()
		);
	}

	#[test]
	fn NegativeControlRejectsInvalidDerivedRows() {
		let Good = vec![crate::Derivation::Functionality::Row_Of(&Row(
			"Functionality:A",
		))];

		assert!(
			Check_Derived_Rows(&Good).is_empty(),
			"valid derived row passes: {:?}",
			Check_Derived_Rows(&Good)
		);

		let mut Wrong_Key = Good[0].clone();

		Wrong_Key.Key = String::from("Functionality:Other");

		assert!(!Check_Derived_Rows(&[Wrong_Key]).is_empty());

		let mut Wrong_Kind = Good[0].clone();

		Wrong_Kind.Kind = Store::Derived::Kind::DerivedKindEnum::TypeDescriptor;

		assert!(!Check_Derived_Rows(&[Wrong_Kind]).is_empty());

		assert!(
			!Check_Derived_Rows(&[Good[0].clone(), Good[0].clone()]).is_empty()
		);
	}

	#[test]
	fn NegativeControlRejectsInvalidClosedLabels() {
		assert!(Check_Closed_Labels().is_empty());

		assert!(Label_Error("Validator", "family", Closed_Families).is_none());

		assert!(Label_Error("Invented", "family", Closed_Families).is_some());

		assert!(Label_Error("Invented", "plane", Closed_Planes).is_some());

		assert!(
			Label_Error("Invented", "primitive", Closed_Primitives).is_some()
		);
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use Common::Notice::{
	ContainerCount,
	Functionality,
	FunctionalityFamily,
	FunctionalityPlane,
	FunctionalityPrimitive,
	NoticeStatus,
	Placeholder,
	PlaceholderFields,
	PlaceholderState,
	Slot,
};
use ::ValidateModel::{Options, Report};

use crate::Functionality::Claims::{Claim, ClaimFields};
