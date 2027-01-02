//! # FeatureCoverage::Model: typed feature taxonomy rows, coverage cells and the view
//!
//! ## Contract
//!
//! - `CoverageClass` is the closed parity class of one cell: `Stock` (stock
//!   upstream 1:1), `NativeGlue` (shared host-boundary owner), `Disabled`
//!   (explicit typed disable with a reason) or `Gap` (missing coverage evidence
//!   naming the owner that must close it).
//! - `FeatureRow` is one feature taxonomy row `{FeatureID, Kind, Name,
//!   Capability, OwnerClass, DisabledReason, Evidence, Provenance,
//!   ReachableIn}`; `CoverageCellRow` is one `(FeatureID, profile)` coverage
//!   cell `{FeatureID, FeatureKind, Variant, Group, Class, Owner, Capability,
//!   Reason, Verification, Evidence}`. `Variant` is the generated profile name
//!   and `Group` is its `(Variant, Shell, Workbench, Preset)` variant group.
//! - `Matrix` carries the rows, the variant groups, invariants, gaps, counts
//!   and the canonical digest; `Rows` projects the rows into the
//!   `Store::Derived` `FeatureArea` and `FeatureCoverage` row kinds; no second
//!   JSON or hand table is written.
//! - `CoverageClass` is declared once through
//!   `Common::Notice::Define_Closed_Enum!`; `Key`/`All`/`From_Key` delegate to
//!   the generated `As_Str`/`ALL`/`From_Str`, and the matrix legend and the
//!   cell validation both read that one vocabulary.
//!
//! ## Limits
//!
//! - Holds typed rows only; `Derive` classifies, `Validate` owns the invariant
//!   decisions and `Render` owns the digest, certificate and publication.

use serde::{Deserialize, Serialize};

/// Closed coverage class of one `(feature, profile)` cell.
///
/// One authored closed-family declaration; the canonical labels and `ALL`
/// order come from the variant list. `Key`/`All`/`From_Key` remain as
/// compatibility wrappers over the generated `As_Str`/`ALL`/`From_Str`.
Common::Notice::Define_Closed_Enum!(
	CoverageClass,
	Stock,
	NativeGlue,
	Disabled,
	Gap
);

impl CoverageClass {
	/// Canonical class label (`Stock`, `NativeGlue`, `Disabled`, `Gap`).
	pub fn Key(&self) -> &'static str { self.As_Str() }

	/// Every class in stable severity order (stock, native glue, disabled,
	/// gap).
	pub fn All() -> &'static [CoverageClass] { Self::ALL }

	/// Parses a canonical class label.
	pub fn From_Key(Key: &str) -> Option<CoverageClass> { Self::From_Str(Key) }
}

/// Key of one `(Variant, Shell, Workbench, Preset)` variant group.
pub fn Group_Key(
	Variant: &str,

	Shell: &str,

	Workbench: &str,

	Preset: &str,
) -> String {
	format!("{Variant}|{Shell}|{Workbench}|{Preset}")
}

/// One feature taxonomy row (the Container body of `FeatureArea`).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FeatureRow {
	/// Upstream feature area id (`workbench:chat`, `extension:git`, ...).
	pub FeatureID: String,

	/// Closed upstream kind (`WorkbenchArea`, `BuiltInExtension`, ...).
	pub Kind: String,

	/// Display name of the upstream area.
	pub Name: String,

	/// FeatureCore capability label, or empty when none is derivable.
	pub Capability: String,

	/// Aggregate owner class across the profiles
	/// (`Stock`/`NativeGlue`/`Disabled`/`Gap`).
	pub OwnerClass: String,

	/// Global disable reason, or empty when the feature is not disabled.
	pub DisabledReason: String,

	/// Upstream and typed evidence the class reads.
	pub Evidence: String,

	/// Producing owner row.
	pub Provenance: String,

	/// Workbench entry sides reaching the area (`common`, `desktop`, `web`).
	pub ReachableIn: Vec<String>,
}

/// One per-profile coverage cell (the Container body of `FeatureCoverage`).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CoverageCellRow {
	/// Feature area id of this cell.
	pub FeatureID: String,

	/// Upstream kind of the feature area.
	pub FeatureKind: String,

	/// Generated profile name.
	pub Variant: String,

	/// `(Variant, Shell, Workbench, Preset)` group key of the profile.
	pub Group: String,

	/// Closed class label (`Stock`/`NativeGlue`/`Disabled`/`Gap`).
	pub Class: String,

	/// Owner plane of the class (`Sky`, `Cocoon`, `Mountain`, `Rest`, `None`,
	/// ...).
	pub Owner: String,

	/// FeatureCore capability label of the cell, or empty.
	pub Capability: String,

	/// Reason for a `Disabled`/`Gap`/`NativeGlue` class; empty for plain
	/// `Stock`.
	pub Reason: String,

	/// Closed `Common::Surface::State::Verification` label
	/// (`None`/`Static`/...).
	pub Verification: String,

	/// Typed evidence the class reads.
	pub Evidence: String,
}

/// One variant group of generated profiles.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct VariantGroupRow {
	/// Group key `Variant|Shell|Workbench|Preset`.
	pub Group: String,

	pub Variant: String,

	pub Shell: String,

	pub Workbench: String,

	pub Preset: String,

	/// Number of generated profiles in the group.
	pub Profiles: usize,
}

/// One structural invariant that must hold.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct InvariantRow {
	pub ID: String,

	pub Ok: bool,

	pub Detail: String,
}

/// One non-fatal gap or follow-up the view reports.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct GapRow {
	pub ID: String,

	pub Detail: String,
}

/// Summary counts of the view.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CountsRow {
	pub Features: usize,

	pub WorkbenchAreas: usize,

	pub BuiltInExtensions: usize,

	pub ProductFeatures: usize,

	pub ApiNamespaces: usize,

	pub Profiles: usize,

	pub VariantGroups: usize,

	pub Cells: usize,

	pub StockCells: usize,

	pub NativeGlueCells: usize,

	pub DisabledCells: usize,

	pub GapCells: usize,
}

/// The complete feature taxonomy and per-profile coverage view.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Matrix {
	pub Schema: String,

	pub Version: String,

	pub Domain: String,

	pub Features: Vec<FeatureRow>,

	pub Cells: Vec<CoverageCellRow>,

	pub Groups: Vec<VariantGroupRow>,

	pub Invariants: Vec<InvariantRow>,

	pub Gaps: Vec<GapRow>,

	pub Counts: CountsRow,

	pub Digest: String,
}

impl Matrix {
	/// Whether every structural invariant holds.
	pub fn Ok(&self) -> bool { self.Invariants.iter().all(|Each| Each.Ok) }
}

fn Text(Name: &str, Value: &str) -> Store::Derived::Column::DerivedColumn {
	Store::Derived::Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Store::Derived::Value::DerivedValueEnum::Text(Value.to_string()),
	}
}

fn List(
	Name: &str,

	Values: &[String],
) -> Store::Derived::Column::DerivedColumn {
	Store::Derived::Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Store::Derived::Value::DerivedValueEnum::TextList(
			Values.to_vec(),
		),
	}
}

fn Row(
	Kind: Store::Derived::Kind::DerivedKindEnum,

	Key: String,

	Values: Vec<Store::Derived::Column::DerivedColumn>,

	Provenance: &str,

	Digest: &str,
) -> Store::Derived::Row::DerivedRowType {
	Store::Derived::Row::DerivedRowType {
		Kind,

		Key,

		Values,

		Provenance: Provenance.to_string(),

		Source_Digest: Digest.to_string(),
	}
}

/// Project the view into the `FeatureArea` and `FeatureCoverage` derived rows.
pub fn Rows(Matrix: &Matrix) -> Vec<Store::Derived::Row::DerivedRowType> {
	let Provenance =
		format!("{}@{}", crate::Contract::DomainID, crate::Contract::Version);

	let Digest = Matrix.Digest.as_str();

	let mut Out: Vec<Store::Derived::Row::DerivedRowType> = Vec::new();

	for Feature in &Matrix.Features {
		Out.push(Row(
			Store::Derived::Kind::DerivedKindEnum::FeatureArea,
			Feature.FeatureID.clone(),
			vec![
				Text("Capability", Feature.Capability.as_str()),
				Text("DisabledReason", Feature.DisabledReason.as_str()),
				Text("Evidence", Feature.Evidence.as_str()),
				Text("FeatureID", Feature.FeatureID.as_str()),
				Text("Kind", Feature.Kind.as_str()),
				Text("Name", Feature.Name.as_str()),
				Text("OwnerClass", Feature.OwnerClass.as_str()),
				Text("Provenance", Feature.Provenance.as_str()),
				List("ReachableIn", &Feature.ReachableIn),
			],
			Provenance.as_str(),
			Digest,
		));
	}

	for Cell in &Matrix.Cells {
		Out.push(Row(
			Store::Derived::Kind::DerivedKindEnum::FeatureCoverage,
			format!("Feature/{}@{}", Cell.FeatureID, Cell.Variant),
			vec![
				Text("Capability", Cell.Capability.as_str()),
				Text("Class", Cell.Class.as_str()),
				Text("Evidence", Cell.Evidence.as_str()),
				Text("FeatureID", Cell.FeatureID.as_str()),
				Text("FeatureKind", Cell.FeatureKind.as_str()),
				Text("Group", Cell.Group.as_str()),
				Text("Owner", Cell.Owner.as_str()),
				Text("Reason", Cell.Reason.as_str()),
				Text("Variant", Cell.Variant.as_str()),
				Text("Verification", Cell.Verification.as_str()),
			],
			Provenance.as_str(),
			Digest,
		));
	}

	Out
}

#[cfg(test)]
mod Tests {
	use super::CoverageClass;

	#[test]
	fn Coverage_Class_Table_Covers_Every_Key() {
		assert_eq!(CoverageClass::ALL.len(), 4);

		let Expected = ["Stock", "NativeGlue", "Disabled", "Gap"];

		let All = CoverageClass::All();

		assert_eq!(All.len(), Expected.len());

		for (Each, Key) in All.iter().zip(Expected) {
			assert_eq!(Each.As_Str(), Key);

			assert_eq!(Each.Key(), Key);

			assert_eq!(CoverageClass::From_Key(Key), Some(*Each));

			assert_eq!(CoverageClass::From_Str(Key), Some(*Each));
		}

		assert_eq!(CoverageClass::From_Key("stock"), None);

		assert_eq!(CoverageClass::From_Key("Unknown"), None);
	}
}
