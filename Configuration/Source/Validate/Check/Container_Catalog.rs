//! # Validate::Check::Container_Catalog: canonical Carrier/Container/Ontology catalog inventory gate
//!
//! ## Contract
//!
//! - The catalog is the typed inventory of the canonical Carrier/Container set,
//!   its aliases, the measurement value types, the Placeholder set and the
//!   Canonical Type Ontology layer (`TypeDescriptor`, `TypeRegistry`,
//!   `TypeGraph`, `TypeRelation`, `TypeFamily`, `TypeCategory`, `MetaType`,
//!   `TypeRole`, `Capability`, `UniversalType`, `TypeSchema`, `TypeInstance`,
//!   `TypeField`, `TypeLink`).
//! - Every required catalog symbol must be defined once in the domain-neutral
//!   Substrate core or the canonical Common owner (or re-exported from one),
//!   must have exactly one owner, and every closed enum symbol must carry the
//!   `ALL`/`As_Str`/`From_Str` helpers.
//! - `Check_Catalog_Rows` enforces missing symbols, duplicate symbols,
//!   duplicate owners, open closed-enums and empty group/symbol labels; the
//!   catalog coverage, fulfillment, impact, capacity and budget rows reuse the
//!   single measurement algebra owner
//!   `Container_Measurement::Check_Measurement_Rows`.
//! - Registered in `Validate/Check.rs` and `Registry::Validators::Fn`; covered
//!   by the generated VerificationMatrix coverage row `container-catalog`;
//!   negative controls live in the module tests.
//!
//! ## Limits
//!
//! - Static source scan of the canonical owners plus pure typed catalog-row
//!   checks; no compile, regeneration or runtime probe.

/// Canonical directories scanned for catalog definitions.
const Canonical_Roots: &[&str] =
	&["Substrate", "Element/Common/Configuration/Source"];

/// Canonical Carrier/Container core symbols.
pub const Core_Symbols: &[&str] = &[
	"Carrier",
	"Container",
	"Sort",
	"Entity",
	"Kind",
	"Link",
	"Facet",
	"Channel",
	"Placeholder",
	"PlaceholderState",
	"PlaceholderFields",
	"Universe",
	"Nest",
	"Atom",
];

/// Canonical Carrier/Container aliases.
pub const Alias_Symbols: &[&str] =
	&["Notice", "Row", "Edge", "SurfaceDescriptor"];

/// Canonical Container measurement value and row types.
pub const Measurement_Symbols: &[&str] = &[
	"ContainerUnit",
	"ContainerCount",
	"ContainerWeight",
	"ContainerRatio",
	"ContainerDimension",
	"ContainerQuantity",
	"ContainerMeasure",
	"ContainerRange",
	"ContainerDelta",
	"ContainerRate",
	"ContainerScore",
	"ContainerMeasurement",
	"ContainerCoverage",
	"ContainerFulfillment",
	"ContainerImpact",
	"ContainerProgress",
	"ContainerCapacity",
	"ContainerBudget",
	"ContainerQuota",
	"ContainerCost",
	"ContainerScoreRow",
	"MeasurementRowFields",
];

/// Canonical Type Ontology layer symbols.
pub const Ontology_Symbols: &[&str] = &[
	"TypeDescriptor",
	"TypeRegistry",
	"TypeGraph",
	"TypeRelation",
	"TypeFamily",
	"TypeCategory",
	"MetaType",
	"TypeRole",
	"Capability",
	"UniversalType",
	"TypeSchema",
	"TypeInstance",
	"TypeField",
	"TypeLink",
];

/// Maximum catalog symbol capacity.
const Capacity_Allowance: u64 = 512;

/// One catalog inventory row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogRow {
	/// Canonical symbol name.
	pub Symbol: String,

	/// Catalog group (`Core`, `Alias`, `Measurement`, `Ontology`).
	pub Group: &'static str,

	/// Whether a canonical definition exists.
	pub Defined: bool,

	/// Whether the symbol is re-exported by a canonical owner.
	pub Reexported: bool,

	/// Every file that defines the symbol.
	pub Owners: Vec<String>,

	/// Whether the symbol is a closed enum.
	pub Closed_Enum: bool,

	/// Whether the closed enum carries `ALL`/`As_Str`/`From_Str`.
	pub Closed_Enum_Ok: bool,
}

/// Enforces the catalog inventory laws over typed rows.
pub fn Check_Catalog_Rows(Rows: &[CatalogRow]) -> Vec<String> {
	let mut Errors: Vec<String> = Vec::new();

	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

	for Row in Rows {
		if Row.Symbol.trim().is_empty() {
			Errors.push(String::from(
				"container-catalog: catalog row has an empty Symbol",
			));

			continue;
		}

		if Row.Group.trim().is_empty() {
			Errors.push(format!(
				"container-catalog: `{}` has an empty catalog group",
				Row.Symbol
			));
		}

		if !Seen.insert(Row.Symbol.clone()) {
			Errors.push(format!(
				"container-catalog: `{}` appears more than once in the catalog inventory",
				Row.Symbol
			));
		}

		if !Row.Defined && !Row.Reexported {
			Errors.push(format!(
				"container-catalog: canonical symbol `{}` is neither defined nor re-exported",

				Row.Symbol
			));

			continue;
		}

		if Row.Defined && Row.Owners.is_empty() {
			Errors.push(format!(
				"container-catalog: `{}` is marked defined without an owner file",
				Row.Symbol
			));
		}

		if Row.Owners.len() > 1 {
			Errors.push(format!(
				"container-catalog: `{}` has {} owners ({}); keep one canonical owner",
				Row.Symbol,
				Row.Owners.len(),
				Row.Owners.join(", ")
			));
		}

		if Row.Defined && Row.Closed_Enum && !Row.Closed_Enum_Ok {
			Errors.push(format!(
				"container-catalog: closed enum `{}` lacks the ALL/As_Str/From_Str helpers",
				Row.Symbol
			));
		}
	}

	Errors
}

/// Runs the catalog inventory, coverage, fulfillment, impact, capacity and
/// budget gates.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("container-catalog");

	let Filter = |Relative: &str| {
		!Is_Test_Path(Relative)
			&& (Relative.contains("Carrier")
				|| Relative.contains("Container")
				|| Relative.contains("Ontology")
				|| Relative.contains("Notice")
				|| Relative.contains("Placeholder")
				|| Relative.contains("Measure"))
	};

	let Files = match Read_Tree(&Root, Canonical_Roots, &Filter) {
		Ok(Files) => Files,

		Err(Why) => {
			Out.Error("readable", &Why);

			return Out;
		},
	};

	let Groups: &[(&'static str, &[&str])] = &[
		("Core", Core_Symbols),
		("Alias", Alias_Symbols),
		("Measurement", Measurement_Symbols),
		("Ontology", Ontology_Symbols),
	];

	let mut Rows: Vec<CatalogRow> = Vec::new();

	for (Group, Symbols) in Groups {
		for Symbol in *Symbols {
			let Owners = Owners_Of(&Files, Symbol);

			let Defined = !Owners.is_empty();

			let Reexported = Any_Reexports(&Files, Symbol);

			let Enum_Files: Vec<&SourceFile> = Files
				.iter()
				.filter(|Each| {
					!Is_Generated(&Each.Text)
						&& Each.Text.contains(&format!("pub enum {Symbol}"))
				})
				.collect();

			let Closed_Enum = !Enum_Files.is_empty();

			let Closed_Enum_Ok = !Closed_Enum
				|| Enum_Files
					.iter()
					.any(|Each| Has_Closed_Enum_Helpers(&Each.Text));

			Rows.push(CatalogRow {
				Symbol: (*Symbol).to_string(),
				Group,
				Defined,
				Reexported,
				Owners,
				Closed_Enum,
				Closed_Enum_Ok,
			});
		}
	}

	let Catalog_Errors = Check_Catalog_Rows(&Rows);

	let Required_Count = Rows.len() as u64;

	let Defined_Count = Rows.iter().filter(|Each| Each.Defined).count() as u64;

	let Covered_Count =
		Rows.iter().filter(|Each| Each.Defined || Each.Reexported).count()
			as u64;

	let Affected_Count = Covered_Count;

	let Duplicate_Owners =
		Rows.iter().filter(|Each| Each.Owners.len() > 1).count() as u64;

	let Required_Containers = ContainerCount::New(Required_Count);

	let mut Measurement_Rows: Vec<ContainerMeasurement> = Vec::new();

	let mut Measurement_Errors: Vec<String> = Vec::new();

	for Result in [
		New_Coverage(
			"container-catalog:coverage",
			ContainerCount::New(Covered_Count),
			Required_Containers,
		)
		.map(|Row| ContainerMeasurement::From_Body(Row.NoticeID, Row.Body)),
		New_Fulfillment(
			"container-catalog:fulfillment",
			ContainerCount::New(Defined_Count),
			Required_Containers,
		)
		.map(|Row| ContainerMeasurement::From_Body(Row.NoticeID, Row.Body)),
		New_Impact(
			"container-catalog:impact",
			ContainerCount::New(Affected_Count),
			Required_Containers,
		)
		.map(|Row| ContainerMeasurement::From_Body(Row.NoticeID, Row.Body)),
		New_Capacity(
			"container-catalog:capacity",
			ContainerCount::New(Defined_Count),
			ContainerCount::New(Capacity_Allowance),
		)
		.map(|Row| ContainerMeasurement::From_Body(Row.NoticeID, Row.Body)),
		New_Budget(
			"container-catalog:budget",
			ContainerCount::New(Duplicate_Owners),
			ContainerCount::Zero(),
		)
		.map(|Row| ContainerMeasurement::From_Body(Row.NoticeID, Row.Body)),
	] {
		match Result {
			Ok(Row) => Measurement_Rows.push(Row),

			Err(Why) => Measurement_Errors.push(Why.to_string()),
		}
	}

	Measurement_Errors.extend(Check_Measurement_Rows(&Measurement_Rows));

	for Error in Catalog_Errors {
		Out.Error("catalog-inventory", &Error);
	}

	for Error in Measurement_Errors {
		Out.Error("catalog-measurement", &Error);
	}

	if Out.Counts().Error == 0 {
		Out.Pass(
			"catalog-inventory",

			&format!(
				"catalog inventory covers {} canonical Containers ({} defined, {} re-exported) with one owner each",

				Coverage_Summary(Covered_Count, Required_Count),

				Defined_Count,

				Rows.iter().filter(|Each| Each.Reexported).count()
			),
		);
	}

	Out
}

#[cfg(test)]
mod Test {
	use super::*;

	fn Row(Symbol: &str, Defined: bool, Reexported: bool) -> CatalogRow {
		CatalogRow {
			Symbol: Symbol.to_string(),

			Group: "Core",

			Defined,

			Reexported,

			Owners: match Defined {
				true => {
					vec![String::from("Substrate/Carrier/Source/Container.rs")]
				},

				false => Vec::new(),
			},

			Closed_Enum: false,

			Closed_Enum_Ok: true,
		}
	}

	#[test]
	fn NegativeControlRejectsMissingTypeAndOpenEnum() {
		let Good =
			vec![Row("Container", true, true), Row("Notice", true, true)];

		assert!(Check_Catalog_Rows(&Good).is_empty());

		let Missing =
			vec![Row("Container", true, true), Row("Universe", false, false)];

		assert!(!Check_Catalog_Rows(&Missing).is_empty());

		let mut Duplicate_Owner = Good.clone();

		Duplicate_Owner[0].Owners.push(String::from(
			"Element/Common/Configuration/Source/Container.rs",
		));

		assert!(!Check_Catalog_Rows(&Duplicate_Owner).is_empty());

		let mut Open_Enum = Good.clone();

		Open_Enum[0].Closed_Enum = true;

		Open_Enum[0].Closed_Enum_Ok = false;

		assert!(!Check_Catalog_Rows(&Open_Enum).is_empty());

		let Duplicate_Row =
			vec![Row("Container", true, true), Row("Container", true, true)];

		assert!(!Check_Catalog_Rows(&Duplicate_Row).is_empty());

		let Empty = vec![Row("", true, true)];

		assert!(!Check_Catalog_Rows(&Empty).is_empty());
	}
}

use bbtree::unsync::BBTreeSet;
use Common::Notice::{
	ContainerCount,
	ContainerMeasurement,
	New_Budget,
	New_Capacity,
	New_Coverage,
	New_Fulfillment,
	New_Impact,
};
use ::ValidateModel::{Options, Report};

use super::{
	Container_Measurement::{Check_Measurement_Rows, Coverage_Summary},
	Container_Scan::{
		Any_Reexports,
		Has_Closed_Enum_Helpers,
		Is_Generated,
		Is_Test_Path,
		Owners_Of,
		Read_Tree,
		SourceFile,
	},
};
