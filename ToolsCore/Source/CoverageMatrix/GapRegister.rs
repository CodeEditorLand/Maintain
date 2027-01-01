//! # ToolsCore::CoverageMatrix::GapRegister: derive the parity gap register from facts and certificates
//!
//! ## Contract
//!
//! - `Derive(Root) -> Result<Option<Vec<Row>>, String>` reads the Rest
//!   `Store::Upstream::VSCodeAPI` fact and the Maintain derived
//!   `Store::Derived` `Surface`, `Protocol`, `ReactorConformanceCertificate`,
//!   `FeatureArea` and `FeatureCoverage` rows from `Target/Knowledge.redb` and
//!   projects typed parity-gap Container rows (`Row =
//!   Common::Notice::Row<ParityGapKind>`, body `GapRow` with
//!   Kind/ID/Status/Detail, validated through the Kind hook):
//!   - a declared upstream API whose effective surface provider is
//!     `Passthrough`, `Unknown`, `Missing`, `None` or absent (`Status =
//!     Missing`);
//!   - a `Protocol` gap row (`RowKind = Gap`, `Status = Missing`);
//!   - a `ReactorConformanceCertificate` certificate row with `Gaps > 0`
//!     (`Status = Stub`);
//!   - a feature coverage cell aggregated per `(FeatureID, variant group)`: any
//!     `Gap` cell yields `Status = Missing`, else any `Disabled` cell yields
//!     `Status = Disabled` with its reason (explicit typed decisions are listed
//!     separately from coverage gaps); the row key is
//!     `Feature/<FeatureID>@<Group>` and carries the cell owner and reason.
//!   - a missing derived `FeatureCoverage` row set is a loud error naming
//!     `Maintain FeatureCoverage`, never an empty register.
//! - `Render(Rows)` projects the rows into the Markdown `Status | Item |
//!   Detail` table cells; `Compare` reports any drift between the derived rows
//!   and the matrix table. No second JSON or derived table is written.
//! - `Input_Digest(Root)` folds the upstream fact family digest and the
//!   canonical digest of the five derived row kinds into the `--Fix` cache
//!   input so a fact, certificate or coverage cell change invalidates a cached
//!   matrix.
//! - `None` is returned when the knowledge store is absent; callers then keep
//!   the structural checks only and never invent gap rows.
//!
//! ## Limits
//!
//! - Derives only the gap register rows; section 1 status comes from the
//!   effective surface providers rendered by `CoverageMatrix::Render`.
//! - Uses the existing `Surface`, `Protocol`, `ReactorConformanceCertificate`
//!   and feature coverage owners; no parallel extraction or stored gap table.

/// One derived parity gap row body (the Container body of `ParityGapKind`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GapRow {
	pub Kind: String,

	pub ID: String,

	pub Status: String,

	pub Detail: String,
}

impl GapRow {
	/// The three Markdown cells of this row.
	pub(super) fn Cells(&self) -> Vec<String> {
		vec![self.Status.clone(), format!("`{}`", self.ID), self.Detail.clone()]
	}
}

/// Validates one parity-gap row: every slot is required.
pub(super) fn Validate_Gap_Row(Row: &GapRow) -> Result<(), String> {
	if Row.Kind.trim().is_empty()
		|| Row.ID.trim().is_empty()
		|| Row.Status.trim().is_empty()
		|| Row.Detail.trim().is_empty()
	{
		return Err(format!(
			"parity-gap `{}`: Kind, ID, Status and Detail are required",
			Row.ID
		));
	}

	Ok(())
}

Common::Define_Notice_Kind!(
	ParityGapKind,
	"ParityGap",
	GapRow,
	Columns = ["Kind", "ID", "Status", "Detail"],
	Validate = Validate_Gap_Row
);

/// Canonical Container row for one derived parity gap.
pub(super) type Row = Common::Notice::Row<ParityGapKind>;

/// Builds one canonical parity-gap Container row with a stable identity.
pub(super) fn Row_Of(
	Kind: &str,

	ID: String,

	Status: &str,

	Detail: String,
) -> Row {
	Row::From_Body(
		format!("ParityGap:{ID}"),
		GapRow {
			Kind: Kind.to_string(),
			ID,
			Status: Status.to_string(),
			Detail,
		},
	)
}

/// Derive the parity gap register from the knowledge store.
///
/// # Errors
///
/// Returns a message when the store exists but its facts or derived rows
/// cannot be read.
pub(super) fn Derive(Root: &Path) -> Result<Option<Vec<Row>>, String> {
	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	if !Store_Path.is_file() {
		return Ok(None);
	}

	let Facts = Store::Upstream::VSCodeAPI::Read(&Store_Path)
		.map_err(|Why| format!("upstream VSCodeAPI facts: {Why}"))?;

	let Derived = Store::Derived::Read::Snapshot::Fn(&Store_Path)
		.map_err(|Why| format!("derived rows: {Why}"))?;

	let Surface_Rows = Derived
		.Read(Store::Derived::Kind::DerivedKindEnum::Surface)
		.map_err(|Why| format!("derived Surface rows: {Why}"))?;

	let Protocol_Rows = Derived
		.Read(Store::Derived::Kind::DerivedKindEnum::Protocol)
		.map_err(|Why| format!("derived Protocol rows: {Why}"))?;

	let Certificate_Rows = Derived
		.Read(Store::Derived::Kind::DerivedKindEnum::ReactorConformanceCertificate)
		.map_err(|Why| format!("derived ReactorConformanceCertificate rows: {Why}"))?;

	let Coverage_Rows = Derived
		.Read(Store::Derived::Kind::DerivedKindEnum::FeatureCoverage)
		.map_err(|Why| format!("derived FeatureCoverage rows: {Why}"))?;

	if Coverage_Rows.is_empty() {
		return Err(String::from(
			"derived FeatureCoverage rows are absent from Target/Knowledge.redb; run `Maintain FeatureCoverage`",
		));
	}

	if Surface_Rows.is_empty() {
		return Err(String::from(
			"derived Surface rows are absent from Target/Knowledge.redb; run `Maintain Codegen Transport`",
		));
	}

	if Protocol_Rows.is_empty() {
		return Err(String::from(
			"derived Protocol rows are absent from Target/Knowledge.redb; run `Maintain Codegen Protocol`",
		));
	}

	let mut Effective: BBTreeMap<String, String> = BBTreeMap::new();

	let mut Overrides: BBTreeMap<String, String> = BBTreeMap::new();

	let mut Native: BBTreeSet<String> = BBTreeSet::new();

	for Row in &Surface_Rows {
		match Cell(Row, "RowKind").as_deref() {
			Some("Generated") => {
				if let (Some(Surface), Some(Provider)) =
					(Cell(Row, "Surface"), Cell(Row, "Provider"))
				{
					Effective.insert(Surface, Provider);
				}
			},

			Some("Override") => {
				if let (Some(Surface), Some(Provider)) =
					(Cell(Row, "Surface"), Cell(Row, "Provider"))
				{
					Overrides.insert(Surface, Provider);
				}
			},

			Some("Native") => {
				if let Some(Surface) = Cell(Row, "Surface") {
					Native.insert(Surface);
				}
			},

			_ => {},
		}
	}

	for (Surface, Provider) in Overrides {
		Effective.insert(Surface, Provider);
	}

	for Surface in &Native {
		Effective.insert(Surface.clone(), String::from("Native"));
	}

	let mut Rows: Vec<Row> = Vec::new();

	let mut Protocol_Gaps: BBTreeSet<String> = BBTreeSet::new();

	for Row in &Protocol_Rows {
		if Cell(Row, "RowKind").as_deref() != Some("Gap") {
			continue;
		}

		let Surface = Cell(Row, "Surface").unwrap_or_default();

		let Shape = Cell(Row, "Shape").unwrap_or_default();

		let Reason = Cell(Row, "Reason").unwrap_or_default();

		if Surface.is_empty() {
			continue;
		}

		Protocol_Gaps.insert(Surface.clone());

		Rows.push(Row_Of(
			"Protocol",

			format!("RPC/{Surface}"),

			"Missing",

			format!(
				"protocol gap `{Reason}` for shape `{Shape}` on surface `{Surface}`; evidence: `Derived.Protocol`"
			),
		));
	}

	for Surface in &Protocol_Gaps {
		if !Native.contains(Surface) {
			Effective.insert(Surface.clone(), String::from("Missing"));
		}
	}

	for Fact in &Facts {
		let Key = Fact.Key.clone();

		if Key.is_empty() {
			continue;
		}

		let Surface = format!("VSCodeAPI/{}", Key.replacen('.', "/", 1));

		let Provider = Effective
			.get(&Surface)
			.cloned()
			.unwrap_or_else(|| String::from("Absent"));

		if !Is_Gap_Provider(&Provider) {
			continue;
		}

		Rows.push(Row_Of(
			"VSCodeAPI",

			format!("vscode.{Key}"),

			"Missing",

			format!(
				"upstream VSCodeAPI fact `{Key}` maps to surface `{Surface}`, whose effective provider is `{Provider}`; evidence: `Upstream.VSCodeAPI` + `Derived.Surface`"
			),
		));
	}

	for Row in &Certificate_Rows {
		if !Row.Key.starts_with("Certificate/") {
			continue;
		}

		let Gaps = Unsigned(Row, "Gaps").unwrap_or(0);

		if Gaps == 0 {
			continue;
		}

		let Endpoint = Cell(Row, "Endpoint").unwrap_or_default();

		let Family = Cell(Row, "Family").unwrap_or_default();

		let Checks = Unsigned(Row, "Checks").unwrap_or(0);

		let Failed = Unsigned(Row, "Failed").unwrap_or(0);

		let Unsupported = Unsigned(Row, "Unsupported").unwrap_or(0);

		Rows.push(Row_Of(
			"Conformance",

			format!("Conformance/{Endpoint}/{Family}"),

			"Stub",

			format!(
				"reactor conformance certificate `{Family}` for `{Endpoint}` records {Gaps} gap check(s), {Failed} failed and {Unsupported} unsupported of {Checks} checks; evidence: `Derived.ReactorConformanceCertificate`"
			),
		));
	}

	// Feature coverage cells aggregated per (FeatureID, variant group): any
	// Gap cell is a Missing gap row, else any Disabled cell is an explicit
	// Disabled row carrying its reason. Explicit disables stay apart from gaps.
	let mut Aggregates: BBTreeMap<
		(String, String),
		(String, String, String, String),
	> = BBTreeMap::new();

	for Row in &Coverage_Rows {
		let FeatureID = Cell(Row, "FeatureID").unwrap_or_default();

		let Group = Cell(Row, "Group").unwrap_or_default();

		let Class = Cell(Row, "Class").unwrap_or_default();

		if FeatureID.is_empty() || Group.is_empty() {
			continue;
		}

		if Class != "Gap" && Class != "Disabled" {
			continue;
		}

		let Owner = Cell(Row, "Owner").unwrap_or_default();

		let Reason = Cell(Row, "Reason").unwrap_or_default();

		let Feature_Kind = Cell(Row, "FeatureKind").unwrap_or_default();

		let Entry = Aggregates.entry((FeatureID, Group)).or_insert_with(|| {
			(
				String::from("Stock"),
				Feature_Kind.clone(),
				Owner.clone(),
				Reason.clone(),
			)
		});

		if Gap_Rank(&Class) > Gap_Rank(&Entry.0) {
			*Entry = (Class, Feature_Kind, Owner, Reason);
		}
	}

	for ((FeatureID, Group), (Class, Feature_Kind, Owner, Reason)) in Aggregates
	{
		let Status = match Class.as_str() {
			"Gap" => "Missing",

			_ => "Disabled",
		};

		Rows.push(Row_Of(
			"Feature",

			format!("Feature/{FeatureID}@{Group}"),

			Status,

			format!(
				"feature `{FeatureID}` ({Feature_Kind}) group `{Group}`: class `{Class}` owner `{Owner}` reason `{Reason}`; evidence: `Derived.FeatureCoverage`"
			),
		));
	}

	for Each in &Rows {
		Each.Validate()?;
	}

	Rows.sort_by(|Left, Right| {
		Left.Body
			.Kind
			.cmp(&Right.Body.Kind)
			.then_with(|| Left.Body.ID.cmp(&Right.Body.ID))
	});

	Rows.dedup_by(|Left, Right| Left.Body.ID == Right.Body.ID);

	Ok(Some(Rows))
}

/// Render the derived rows as Markdown table cells.
pub(super) fn Render(Rows: &[Row]) -> Vec<Vec<String>> {
	Rows.iter().map(|Each| Each.Body.Cells()).collect()
}

/// Compare the table rows read from the matrix with the derived rows.
pub(super) fn Compare(
	Actual: &[Vec<String>],

	Expected: &[Vec<String>],
) -> Vec<String> {
	let Actual_Keys: Vec<String> = Actual
		.iter()
		.map(|Row| {
			Row.iter()
				.map(|Cell| Clean_Cell(Cell))
				.collect::<Vec<_>>()
				.join(" || ")
		})
		.collect();

	let Expected_Keys: Vec<String> = Expected
		.iter()
		.map(|Row| {
			Row.iter()
				.map(|Cell| Clean_Cell(Cell))
				.collect::<Vec<_>>()
				.join(" || ")
		})
		.collect();

	if Actual_Keys == Expected_Keys {
		return Vec::new();
	}

	let mut Drifts: Vec<String> = Vec::new();

	Drifts.push(format!(
		"gap register: {} derived row(s), table lists {}; run --Fix",
		Expected_Keys.len(),
		Actual_Keys.len()
	));

	for Key in &Expected_Keys {
		if !Actual_Keys.contains(Key) {
			Drifts.push(format!("gap register: missing derived row `{Key}`"));
		}
	}

	for Key in &Actual_Keys {
		if !Expected_Keys.contains(Key) {
			Drifts.push(format!("gap register: stale row `{Key}`"));
		}
	}

	Drifts
}

/// Canonical digest of the fact and derived inputs the gap register reads.
pub(super) fn Input_Digest(Root: &Path) -> Option<String> {
	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	if !Store_Path.is_file() {
		return None;
	}

	let Fact_Digest = {
		let Facts =
			Store::Foundation::Family::Snapshot::Fn(&Store_Path).ok()?;

		Facts.Digest(&Store::Upstream::VSCodeAPI::Descriptor().Name()).ok()?
	};

	let Derived = Store::Derived::Read::Snapshot::Fn(&Store_Path).ok()?;

	let mut Rows: Vec<(String, Vec<u8>)> = Vec::new();

	for Kind in [
		Store::Derived::Kind::DerivedKindEnum::Surface,
		Store::Derived::Kind::DerivedKindEnum::Protocol,
		Store::Derived::Kind::DerivedKindEnum::ReactorConformanceCertificate,
		Store::Derived::Kind::DerivedKindEnum::FeatureArea,
		Store::Derived::Kind::DerivedKindEnum::FeatureCoverage,
	] {
		let Kind_Rows = Derived.Read(Kind).ok()?;

		for Row in Kind_Rows {
			let Bytes = Store::Derived::Codec::Encode(&Row).ok()?;

			Rows.push((format!("{}/{}", Kind.Name(), Row.Key), Bytes));
		}
	}

	let Derived_Digest = Hosted::Digest::Rows::Fn(&Rows);

	Some(Hosted::Stage::Digest_Parts(&[
		"land.coverage-matrix-gap-register/2",
		Fact_Digest.as_str(),
		Derived_Digest.as_str(),
	]))
}

fn Gap_Rank(Class: &str) -> u8 {
	match Class {
		"Gap" => 2,

		"Disabled" => 1,

		_ => 0,
	}
}

fn Is_Gap_Provider(Provider: &str) -> bool {
	matches!(
		Provider,
		"Passthrough" | "Unknown" | "Missing" | "None" | "Absent"
	)
}

fn Cell(
	Row: &Store::Derived::Row::DerivedRowType,

	Name: &str,
) -> Option<String> {
	Row.Values.iter().find_map(|Column| {
		if Column.Name != Name {
			return None;
		}

		match &Column.Value {
			Store::Derived::Value::DerivedValueEnum::Text(Text) => {
				Some(Text.clone())
			},

			Store::Derived::Value::DerivedValueEnum::Unsigned(Number) => {
				Some(Number.to_string())
			},

			Store::Derived::Value::DerivedValueEnum::Flag(Flag) => {
				Some(Flag.to_string())
			},

			Store::Derived::Value::DerivedValueEnum::TextList(_) => None,
		}
	})
}

fn Unsigned(
	Row: &Store::Derived::Row::DerivedRowType,

	Name: &str,
) -> Option<usize> {
	Row.Values.iter().find_map(|Column| {
		if Column.Name != Name {
			return None;
		}

		match &Column.Value {
			Store::Derived::Value::DerivedValueEnum::Unsigned(Number) => {
				Some(*Number as usize)
			},

			_ => None,
		}
	})
}

fn Clean_Cell(Cell: &str) -> String { Cell.replace('`', "").trim().to_string() }

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
