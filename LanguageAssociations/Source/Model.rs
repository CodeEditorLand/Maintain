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
pub const Output_Schema: &str = "Land.LanguageAssociations/1";

/// Schema tag of the authored supplemental manifest.
pub const Supplemental_Schema: &str = "Land.LanguageAssociationsSupplemental/1";

/// One fingerprinted input file with its digest.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct InputDigest {
	pub Path: String,

	pub SHA256: String,

	pub Bytes: u64,
}

/// One lowercased extension suffix association in canonical registration order.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ExtensionRow {
	pub Extension: String,

	pub Language: String,
}

/// One lowercased exact filename association in canonical registration order.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct FilenameRow {
	pub Filename: String,

	pub Language: String,
}

/// One lowercased filename glob association in canonical registration order.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PatternRow {
	pub Pattern: String,

	pub Language: String,

	pub OnPath: bool,
}

/// One lowercased language id or alias mapped to its canonical language id.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AliasRow {
	pub Alias: String,

	pub Language: String,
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
	pub Extensions: usize,

	pub Filenames: usize,

	pub FilenamePatterns: usize,

	pub Aliases: usize,

	pub Languages: usize,

	pub Supplemental: usize,
}

/// One non-fatal derivation finding.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Finding {
	pub Severity: String,

	pub Code: String,

	pub Message: String,

	pub Subject: Option<String>,
}

/// Typed output of the `Maintain.LanguageAssociations` derivation.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Output {
	pub Schema: String,

	pub Digest: String,

	pub Extensions: Vec<ExtensionRow>,

	pub Filenames: Vec<FilenameRow>,

	pub FilenamePatterns: Vec<PatternRow>,

	pub Aliases: Vec<AliasRow>,

	pub LanguageIDs: Vec<String>,

	pub Counts: Counts,

	pub Findings: Vec<Finding>,

	pub Inputs: Vec<InputDigest>,
}

/// Canonical language-id sets extracted from the contribution fact and supplemental manifest.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Language_ID_Set {
	/// Sorted, unique language ids declared by extension contribution languages and
	/// supplemental Languages rows, excluding AlwaysIDs.
	pub Contributed: Vec<String>,

	/// Sorted, unique always-present language ids from supplemental AlwaysIDs.
	pub AlwaysIDs: Vec<String>,
}

impl Language_ID_Set {
	/// Sorted, unique union of Contributed and AlwaysIDs (the association baseline).
	pub fn All(&self) -> Vec<String> {
		let mut All = self.Contributed.clone();

		All.extend(self.AlwaysIDs.iter().cloned());

		All.sort();

		All.dedup();

		All
	}
}

/// Validates one fingerprinted input row: Path and SHA256 are required.
pub fn Validate_Input_Digest(Body: &InputDigest) -> Result<(), String> {
	if Body.Path.trim().is_empty() || Body.SHA256.trim().is_empty() {
		return Err(format!(
			"language-association input `{}`: Path and SHA256 are required",
			Body.Path
		));
	}

	Ok(())
}

/// Validates one extension association row: Extension and Language are
/// required.
pub fn Validate_Extension_Row(Body: &ExtensionRow) -> Result<(), String> {
	if Body.Extension.trim().is_empty() || Body.Language.trim().is_empty() {
		return Err(format!(
			"language-association extension `{}`: Extension and Language are required",
			Body.Extension
		));
	}

	Ok(())
}

/// Validates one filename association row: Filename and Language are required.
pub fn Validate_Filename_Row(Body: &FilenameRow) -> Result<(), String> {
	if Body.Filename.trim().is_empty() || Body.Language.trim().is_empty() {
		return Err(format!(
			"language-association filename `{}`: Filename and Language are required",
			Body.Filename
		));
	}

	Ok(())
}

/// Validates one filename-pattern row: Pattern and Language are required and
/// OnPath matches the glob.
pub fn Validate_Pattern_Row(Body: &PatternRow) -> Result<(), String> {
	if Body.Pattern.trim().is_empty() || Body.Language.trim().is_empty() {
		return Err(format!(
			"language-association filename pattern `{}`: Pattern and Language are required",
			Body.Pattern
		));
	}

	if Body.OnPath != Body.Pattern.contains('/') {
		return Err(format!(
			"language-association filename pattern `{}`: OnPath must be true exactly when the pattern contains `/`",
			Body.Pattern
		));
	}

	Ok(())
}

/// Validates one alias row: Alias and Language are required.
pub fn Validate_Alias_Row(Body: &AliasRow) -> Result<(), String> {
	if Body.Alias.trim().is_empty() || Body.Language.trim().is_empty() {
		return Err(format!(
			"language-association alias `{}`: Alias and Language are required",
			Body.Alias
		));
	}

	Ok(())
}

/// Validates one non-fatal finding: Severity, Code and Message are required.
pub fn Validate_Finding(Body: &Finding) -> Result<(), String> {
	if Body.Severity.trim().is_empty()
		|| Body.Code.trim().is_empty()
		|| Body.Message.trim().is_empty()
	{
		return Err(format!(
			"language-association finding `{}`: Severity, Code and Message are required",
			Body.Code
		));
	}

	Ok(())
}

/// Validates the typed derivation output: schema tag, digest, table counts and
/// sorted unique language ids.
pub fn Validate_Output(Body: &Output) -> Result<(), String> {
	if Body.Schema != Output_Schema {
		return Err(format!(
			"language-association output schema `{}`, expected `{Output_Schema}`",
			Body.Schema
		));
	}

	if Body.Digest.trim().is_empty() {
		return Err(String::from(
			"language-association output: Digest is required",
		));
	}

	let Counts = &Body.Counts;

	if Counts.Extensions != Body.Extensions.len()
		|| Counts.Filenames != Body.Filenames.len()
		|| Counts.FilenamePatterns != Body.FilenamePatterns.len()
		|| Counts.Aliases != Body.Aliases.len()
		|| Counts.Languages != Body.LanguageIDs.len()
	{
		return Err(String::from(
			"language-association output: Counts must equal the table lengths",
		));
	}

	for Window in Body.LanguageIDs.windows(2) {
		if Window[0] >= Window[1] {
			return Err(format!(
				"language-association output: LanguageIDs must be sorted and unique at `{}`",
				Window[1]
			));
		}
	}

	Ok(())
}

// Canonical Container kind for one fingerprinted input row (`Body =
// InputDigest`).
Carrier::Define_Container_Kind!(
	InputDigestKind,
	"LanguageAssociationInput",
	InputDigest,
	Columns = ["Path", "SHA256", "Bytes"],
	Validate = Validate_Input_Digest
);
/// Canonical Container row for one fingerprinted input.
pub type InputDigestContainer = Carrier::Row<InputDigestKind>;

// Canonical Container kind for one extension association row (`Body =
// ExtensionRow`).
Carrier::Define_Container_Kind!(
	ExtensionRowKind,
	"LanguageAssociationExtension",
	ExtensionRow,
	Columns = ["Extension", "Language"],
	Validate = Validate_Extension_Row
);
/// Canonical Container row for one extension association.
pub type ExtensionRowContainer = Carrier::Row<ExtensionRowKind>;

// Canonical Container kind for one filename association row (`Body =
// FilenameRow`).
Carrier::Define_Container_Kind!(
	FilenameRowKind,
	"LanguageAssociationFilename",
	FilenameRow,
	Columns = ["Filename", "Language"],
	Validate = Validate_Filename_Row
);
/// Canonical Container row for one filename association.
pub type FilenameRowContainer = Carrier::Row<FilenameRowKind>;

// Canonical Container kind for one filename-pattern row (`Body = PatternRow`).
Carrier::Define_Container_Kind!(
	PatternRowKind,
	"LanguageAssociationFilenamePattern",
	PatternRow,
	Columns = ["Pattern", "Language", "OnPath"],
	Validate = Validate_Pattern_Row
);
/// Canonical Container row for one filename pattern.
pub type PatternRowContainer = Carrier::Row<PatternRowKind>;

// Canonical Container kind for one alias row (`Body = AliasRow`).
Carrier::Define_Container_Kind!(
	AliasRowKind,
	"LanguageAssociationAlias",
	AliasRow,
	Columns = ["Alias", "Language"],
	Validate = Validate_Alias_Row
);
/// Canonical Container row for one alias association.
pub type AliasRowContainer = Carrier::Row<AliasRowKind>;

// Canonical Container kind for the row counts (`Body = Counts`).
Carrier::Define_Container_Kind!(
	CountsKind,
	"LanguageAssociationCounts",
	Counts,
	Columns = [
		"Extensions",
		"Filenames",
		"FilenamePatterns",
		"Aliases",
		"Languages",
		"Supplemental"
	]
);

/// Canonical Container row for the row counts.
pub type CountsContainer = Carrier::Row<CountsKind>;

// Canonical Container kind for one non-fatal finding (`Body = Finding`).
Carrier::Define_Container_Kind!(
	FindingKind,
	"LanguageAssociationFinding",
	Finding,
	Columns = ["Severity", "Code", "Message", "Subject"],
	Validate = Validate_Finding
);

/// Canonical Container row for one non-fatal finding.
pub type FindingContainer = Carrier::Row<FindingKind>;

// Canonical Container kind for the typed derivation output (`Body = Output`).
Carrier::Define_Container_Kind!(
	OutputKind,
	"LanguageAssociationOutput",
	Output,
	Columns = [
		"Schema",
		"Digest",
		"Extensions",
		"Filenames",
		"FilenamePatterns",
		"Aliases",
		"LanguageIDs",
		"Counts",
		"Findings",
		"Inputs"
	],
	Validate = Validate_Output
);

/// Canonical Container row for the typed derivation output.
pub type OutputContainer = Carrier::Row<OutputKind>;

impl Counts {
	/// Total rows across every table, measured in Containers (1 row = 1 C).
	pub fn Total(&self) -> Carrier::ContainerCount {
		Carrier::ContainerCount::New(
			(self.Extensions
				+ self.Filenames
				+ self.FilenamePatterns
				+ self.Aliases
				+ self.Languages
				+ self.Supplemental) as u64,
		)
	}

	/// Wraps these counts as one canonical Container row.
	pub fn As_Container(&self) -> CountsContainer {
		CountsContainer::From_Body(
			String::from("LanguageAssociations:Counts"),
			*self,
		)
	}
}

impl InputDigest {
	/// Wraps this input row as one canonical Container row.
	pub fn As_Container(&self) -> InputDigestContainer {
		InputDigestContainer::From_Body(
			format!("Input:{}", self.Path),
			self.clone(),
		)
	}
}

impl ExtensionRow {
	/// Wraps this extension association as one canonical Container row.
	pub fn As_Container(&self) -> ExtensionRowContainer {
		ExtensionRowContainer::From_Body(
			format!("Extension:{}:{}", self.Extension, self.Language),
			self.clone(),
		)
	}
}

impl FilenameRow {
	/// Wraps this filename association as one canonical Container row.
	pub fn As_Container(&self) -> FilenameRowContainer {
		FilenameRowContainer::From_Body(
			format!("Filename:{}:{}", self.Filename, self.Language),
			self.clone(),
		)
	}
}

impl PatternRow {
	/// Wraps this filename pattern as one canonical Container row.
	pub fn As_Container(&self) -> PatternRowContainer {
		PatternRowContainer::From_Body(
			format!("Pattern:{}:{}", self.Pattern, self.Language),
			self.clone(),
		)
	}
}

impl AliasRow {
	/// Wraps this alias association as one canonical Container row.
	pub fn As_Container(&self) -> AliasRowContainer {
		AliasRowContainer::From_Body(
			format!("Alias:{}:{}", self.Alias, self.Language),
			self.clone(),
		)
	}
}

impl Finding {
	/// Wraps this finding as one canonical Container row.
	pub fn As_Container(&self) -> FindingContainer {
		FindingContainer::From_Body(
			format!(
				"Finding:{}:{}",
				self.Code,
				self.Subject.clone().unwrap_or_default()
			),
			self.clone(),
		)
	}
}

impl Output {
	/// Wraps this derivation output as one canonical Container row.
	pub fn As_Container(&self) -> OutputContainer {
		OutputContainer::From_Body(
			String::from("LanguageAssociations:Output"),
			self.clone(),
		)
	}
}
