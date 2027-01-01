//! # Oracle::Record::Report: everything one module declares
//!
//! ## Contract
//!
//! - `RecordReportRow`: everything one module declares.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Record`; the parent module owns the shared contract.

/// Everything one module declares.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RecordReportRow {
	/// The report schema name.
	pub Schema: String,

	/// The source revision the report belongs to.
	pub Revision: String,

	/// What the report observed.
	pub Status: String,

	/// The module path as the source named it.
	pub Path: String,

	/// The language name (`typescript` or `javascript`).
	pub Language: String,

	/// SHA-256 of the whole module text.
	#[serde(rename = "SourceSHA256")]
	pub SourceSHA256: String,

	/// The top-level declarations found.
	pub Declarations: Vec<Declaration>,

	/// The `createProxyIdentifier` bindings found.
	pub Proxies: Vec<Proxy>,

	/// The module imports found.
	pub Imports: Vec<Import>,

	/// The exported names found.
	pub Exports: Vec<String>,

	/// What could not be resolved, named rather than described.
	pub Unresolved: Vec<String>,

	/// Open obligations the report does not resolve.
	pub Demands: Vec<String>,
}

/// Validates one RecordReportRow row: Path is required.
pub fn Validate_RecordReportRow(Body: &RecordReportRow) -> Result<(), String> {
	if Body.Path.trim().is_empty() {
		return Err(String::from("OracleRecordReportRow: Path is required"));
	}

	Ok(())
}

// Canonical OracleRecordReportRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RecordReportRowKind,
	"OracleRecordReportRow",
	RecordReportRow,
	Columns = [
		"Schema",
		"Revision",
		"Status",
		"Path",
		"Language",
		"SourceSHA256",
		"Declarations",
		"Proxies",
		"Imports",
		"Exports",
		"Unresolved",
		"Demands"
	],
	Validate = Validate_RecordReportRow
);

/// Canonical Container row for one RecordReportRow.
pub type RecordReportRowContainer = Carrier::Row<RecordReportRowKind>;

impl RecordReportRow {
	/// Wraps this RecordReportRow row as one canonical Container row.
	pub fn As_Container(&self) -> RecordReportRowContainer {
		RecordReportRowContainer::From_Body(
			format!("OracleRecordReportRow:{}", self.Path),
			self.clone(),
		)
	}
}

use serde::Serialize;

use crate::{
	Record::Declaration::RecordDeclaration as Declaration,
	Scan::{Import::ScanImport as Import, Proxy::ScanProxy as Proxy},
};
