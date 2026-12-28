//! # LanguageAssociations::Model: typed language-association tables
//!
//! ## Contract
//!
//! - `Output` is the typed in-memory result of the derivation: normalized
//!   extension, filename and filename-pattern rows in canonical order, sorted
//!   alias rows, the sorted built-in language-id baseline, row counts,
//!   non-fatal findings and the input digests recorded by the certificate.
//! - Every row type round-trips through serde for the derivation machine's
//!   optional persistent cache.
//!
//! ## Limits
//!
//! - Data only: matching and glob evaluation live in Mountain's resolver, not
//!   in this model.

/// Schema tag of the generated Rust projection.
pub const Output_Schema:&str = "Land.LanguageAssociations/1";

/// Schema tag of the authored supplemental manifest.
pub const Supplemental_Schema:&str = "Land.LanguageAssociationsSupplemental/1";

/// One fingerprinted input file with its digest.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct InputDigest {

	pub Path:String,

	pub SHA256:String,

	pub Bytes:u64,
}

/// One lowercased extension suffix association in canonical registration order.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ExtensionRow {

	pub Extension:String,

	pub Language:String,
}

/// One lowercased exact filename association in canonical registration order.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct FilenameRow {

	pub Filename:String,

	pub Language:String,
}

/// One lowercased filename glob association in canonical registration order.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PatternRow {

	pub Pattern:String,

	pub Language:String,

	pub OnPath:bool,
}

/// One lowercased language id or alias mapped to its canonical language id.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AliasRow {

	pub Alias:String,

	pub Language:String,
}

/// Row counts of the typed tables.
#[derive(
	Clone,
	Copy,
	Debug,
	Default,
	PartialEq,
	Eq,
	serde::Serialize,
	serde::Deserialize,
)]
pub struct Counts {
	pub Extensions:usize,

	pub Filenames:usize,

	pub FilenamePatterns:usize,

	pub Aliases:usize,

	pub Languages:usize,

	pub Supplemental:usize,
}

/// One non-fatal derivation finding.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Finding {
	pub Severity:String,

	pub Code:String,

	pub Message:String,

	pub Subject:Option<String>,
}

/// Typed output of the `Maintain.LanguageAssociations` derivation.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Output {
	pub Schema:String,

	pub Digest:String,

	pub Extensions:Vec<ExtensionRow>,

	pub Filenames:Vec<FilenameRow>,

	pub FilenamePatterns:Vec<PatternRow>,

	pub Aliases:Vec<AliasRow>,

	pub LanguageIDs:Vec<String>,

	pub Counts:Counts,

	pub Findings:Vec<Finding>,

	pub Inputs:Vec<InputDigest>,
}
