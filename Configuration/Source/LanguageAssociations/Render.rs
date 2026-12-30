//! # LanguageAssociations::Render: deterministic Rust projection and certificate
//!
//! ## Contract
//!
//! - `Rust(&Output)`: renders the typed tables into
//!   `Element/Mountain/Configuration/Generated/Fact/LanguageAssociations.rs`
//!   with the producer banner, schema tag, table digest, row counts, one
//!   shared `STRINGS` pool, numeric column tuples and const builders for the
//!   `'static` row tables (`EXTENSIONS`, `FILENAMES`, `FILENAME_PATTERNS`,
//!   `ALIASES`, `LANGUAGE_IDS`). Deterministic: no timestamps, stable row
//!   order, trailing newline.
//! - `Certificate_Text`: renders the canonical `Land.Certificate/1` document
//!   with the engine base key, input/output digests, computed invariants and
//!   metadata.
//! - `Stamp` / `Stamp_Provenance`: fill the engine certificate with the same
//!   provenance fields so `Outcome.Certificate` equals the committed
//!   certificate.
//! - `Artifacts`: the generated Rust table plus its `.certificate.json`.
//!
//! ## Limits
//!
//! - Rendering only; writes happen through `Hosted::Derivation::Machine::Emit`.
//! - The generated file is data, not logic: Mountain owns the matching
//!   semantics over these tables.

use std::fmt::Write as _;

use super::Derive::Domain;

use ::LanguageAssociations::{
	Compute,
	Model::{Counts, Output, Output_Schema},
};

/// Stable domain id of the language-association derivation.
pub const Language_Associations_Domain_ID:&str =
	"Maintain.LanguageAssociations";

/// Semantic version of the language-association derivation.
pub const Language_Associations_Version:&str = "language-associations/1";

/// Producer name carried by the generated banner and certificate.
pub const Language_Associations_Generator:&str =
	"Maintain LanguageAssociations";

/// Exact regeneration command recorded in the certificate and ledger.
pub const Language_Associations_Regen:&str =
	"cargo run -q -p Maintain -- LanguageAssociations";

/// Repository-relative path of the generated Rust projection.
pub const Language_Associations_Rust_Path:&str =
	"Element/Mountain/Configuration/Generated/Fact/LanguageAssociations.rs";

/// Repository-relative path of the generated certificate.
pub const Language_Associations_Certificate_Path:&str = "Element/Mountain/Configuration/Generated/Fact/LanguageAssociations.certificate.json";

/// The shared provenance identity of this generator.
pub fn Provenance_Generator() -> Hosted::Provenance::Emit::Generator {
	Hosted::Provenance::Emit::Generator::New(
		Language_Associations_Generator,
		Language_Associations_Version,
		Language_Associations_Domain_ID,
		Language_Associations_Regen,
	)
}

fn Rust_Str(Text:&str) -> String { format!("{:?}", Text) }

/// Intern one string in the shared generated language-association pool, returning its index.
fn Intern(
	Pool:&mut Vec<String>,

	Index:&mut BBTreeMap<String, usize>,

	Text:&str,
) -> usize {
	if let Some(At) = Index.get(Text) {
		return *At;
	}

	let At = Pool.len();

	Pool.push(Text.to_string());

	Index.insert(Text.to_string(), At);

	At
}

/// Render the generated Rust language-association tables.
pub fn Rust(Output:&Output) -> String {
	let mut Counts_Text = String::new();

	let Counts {
		Extensions,

		Filenames,

		FilenamePatterns,

		Aliases,

		Languages,

		Supplemental,
	} = Output.Counts;

	let _ = writeln!(Counts_Text, "\tExtensions:{Extensions},");

	let _ = writeln!(Counts_Text, "\tFilenames:{Filenames},");

	let _ = writeln!(Counts_Text, "\tFilenamePatterns:{FilenamePatterns},");

	let _ = writeln!(Counts_Text, "\tAliases:{Aliases},");

	let _ = writeln!(Counts_Text, "\tLanguages:{Languages},");

	let _ = writeln!(Counts_Text, "\tSupplemental:{Supplemental},");

	let mut Pool:Vec<String> = Vec::new();

	let mut Index:BBTreeMap<String, usize> = BBTreeMap::new();

	let mut ExtensionColumns = String::new();

	for Row in &Output.Extensions {
		let Extension = Intern(&mut Pool, &mut Index, &Row.Extension);

		let Language = Intern(&mut Pool, &mut Index, &Row.Language);

		let _ = writeln!(ExtensionColumns, "\t({Extension}, {Language}),");
	}

	let mut FilenameColumns = String::new();

	for Row in &Output.Filenames {
		let Filename = Intern(&mut Pool, &mut Index, &Row.Filename);

		let Language = Intern(&mut Pool, &mut Index, &Row.Language);

		let _ = writeln!(FilenameColumns, "\t({Filename}, {Language}),");
	}

	let mut PatternColumns = String::new();

	for Row in &Output.FilenamePatterns {
		let Pattern = Intern(&mut Pool, &mut Index, &Row.Pattern);

		let Language = Intern(&mut Pool, &mut Index, &Row.Language);

		let _ = writeln!(
			PatternColumns,
			"\t({Pattern}, {Language}, {}),",
			Row.OnPath
		);
	}

	let mut AliasColumns = String::new();

	for Row in &Output.Aliases {
		let Alias = Intern(&mut Pool, &mut Index, &Row.Alias);

		let Language = Intern(&mut Pool, &mut Index, &Row.Language);

		let _ = writeln!(AliasColumns, "\t({Alias}, {Language}),");
	}

	let mut Language_ID_Columns = String::new();

	for ID in &Output.LanguageIDs {
		let At = Intern(&mut Pool, &mut Index, ID);

		let _ = writeln!(Language_ID_Columns, "\t{At},");
	}

	let mut Strings = String::new();

	for Value in &Pool {
		let _ = writeln!(Strings, "\t{},", Rust_Str(Value));
	}

	let Schema = Rust_Str(&Output.Schema);

	let Digest = Rust_Str(&Output.Digest);

	let ExtensionCount = Extensions.to_string();

	let FilenameCount = Filenames.to_string();

	let PatternCount = FilenamePatterns.to_string();

	let AliasCount = Aliases.to_string();

	let LanguageIDCount = Languages.to_string();

	::Generator::Render::Template::Fill(
		include_str!("Render/Rust.template"),
		&[
			("SCHEMA", Schema.as_str()),
			("DIGEST", Digest.as_str()),
			("COUNTS", Counts_Text.as_str()),
			("STRINGS", Strings.as_str()),
			("EXTENSION_COLUMNS", ExtensionColumns.as_str()),
			("FILENAME_COLUMNS", FilenameColumns.as_str()),
			("FILENAME_PATTERN_COLUMNS", PatternColumns.as_str()),
			("ALIAS_COLUMNS", AliasColumns.as_str()),
			("LANGUAGE_ID_COLUMNS", Language_ID_Columns.as_str()),
			("EXTENSION_COUNT", ExtensionCount.as_str()),
			("FILENAME_COUNT", FilenameCount.as_str()),
			("FILENAME_PATTERN_COUNT", PatternCount.as_str()),
			("ALIAS_COUNT", AliasCount.as_str()),
			("LANGUAGE_ID_COUNT", LanguageIDCount.as_str()),
		],
	)
}

/// Computed structural invariants of the typed tables.
pub fn Invariants(Output:&Output) -> Vec<Hosted::Certificate::Invariant> {
	use Hosted::Certificate::Invariant;

	let Digest_Ok = Compute::Digest_Of(Output) == Output.Digest;

	let Schema_Ok = Output.Schema == Output_Schema;

	let Counts_Ok = Output.Counts.Extensions == Output.Extensions.len()
		&& Output.Counts.Filenames == Output.Filenames.len()
		&& Output.Counts.FilenamePatterns == Output.FilenamePatterns.len()
		&& Output.Counts.Aliases == Output.Aliases.len()
		&& Output.Counts.Languages == Output.LanguageIDs.len();

	let Tables_Ok = Output.Extensions.iter().all(|Row| {
		!Row.Extension.is_empty()
			&& !Row.Language.is_empty()
			&& Row.Extension == Row.Extension.to_ascii_lowercase()
	}) && Output.Filenames.iter().all(|Row| {
		!Row.Filename.is_empty()
			&& !Row.Language.is_empty()
			&& Row.Filename == Row.Filename.to_ascii_lowercase()
	}) && Output.FilenamePatterns.iter().all(|Row| {
		!Row.Pattern.is_empty()
			&& !Row.Language.is_empty()
			&& Row.Pattern == Row.Pattern.to_ascii_lowercase()
			&& Row.OnPath == Row.Pattern.contains('/')
	}) && Output.Aliases.iter().all(|Row| {
		!Row.Alias.is_empty()
			&& !Row.Language.is_empty()
			&& Row.Alias == Row.Alias.to_ascii_lowercase()
	}) && !Output.LanguageIDs.is_empty();

	let Sorted_Ok = Output
		.LanguageIDs
		.windows(2)
		.all(|Pair| Pair[0].as_str() < Pair[1].as_str())
		&& Output
			.Aliases
			.windows(2)
			.all(|Pair| Pair[0].Alias.as_str() < Pair[1].Alias.as_str());

	vec![
		Invariant {
			ID:String::from("Schema"),

			Ok:Schema_Ok,

			Detail:Output.Schema.clone(),
		},
		Invariant {
			ID:String::from("Digest"),

			Ok:Digest_Ok,

			Detail:Output.Digest.clone(),
		},
		Invariant {
			ID:String::from("Counts"),

			Ok:Counts_Ok,

			Detail:format!(
				"extensions={} filenames={} patterns={} aliases={} languages={} supplemental={}",
				Output.Counts.Extensions,
				Output.Counts.Filenames,
				Output.Counts.FilenamePatterns,
				Output.Counts.Aliases,
				Output.Counts.Languages,
				Output.Counts.Supplemental
			),
		},
		Invariant {
			ID:String::from("Tables"),

			Ok:Tables_Ok && Sorted_Ok,

			Detail:format!(
				"extensions={} filenames={} patterns={} aliases={} languages={} sorted={Sorted_Ok}",
				Output.Extensions.len(),
				Output.Filenames.len(),
				Output.FilenamePatterns.len(),
				Output.Aliases.len(),
				Output.LanguageIDs.len()
			),
		},
	]
}

/// Fill the canonical provenance fields from the typed output.
pub fn Stamp(
	_Input:&super::Derive::Input,

	Output:&Output,

	Outputs:&[(&str, &str)],

	Certificate:&mut Hosted::Derivation::Certificate,
) {
	Hosted::Provenance::Emit::Attach(&Provenance_Generator(), Certificate);

	Certificate.Inputs = Output
		.Inputs
		.iter()
		.map(|Each| {
			Hosted::Certificate::DigestRow {
				Path:Each.Path.clone(),
				Kind:String::from("File"),
				SHA256:Each.SHA256.clone(),
				Bytes:Each.Bytes,
				Policy:String::new(),
			}
		})
		.collect();

	Certificate.Outputs = Outputs
		.iter()
		.map(|(Path, Text)| {
			Hosted::Certificate::DigestRow::From_Text(Path, Text)
				.With_Policy("CheckedIn")
		})
		.collect();

	Certificate.Invariants = Invariants(Output);

	let mut Metadata = BBTreeMap::new();

	Metadata.insert(
		String::from("Counts"),
		serde_json::to_value(&Output.Counts).unwrap_or(serde_json::Value::Null),
	);

	Metadata.insert(
		String::from("Digest"),
		serde_json::Value::String(Output.Digest.clone()),
	);

	Metadata.insert(
		String::from("Findings"),
		serde_json::Value::from(Output.Findings.len() as u64),
	);

	Metadata.insert(
		String::from("Schema"),
		serde_json::Value::String(Output.Schema.clone()),
	);

	Certificate.Metadata = Metadata;

	Certificate.Findings = Output
		.Findings
		.iter()
		.map(|Each| {
			Hosted::Derivation::Finding::New(
				Language_Associations_Domain_ID,
				match Each.Severity.as_str() {
					"Error" => Hosted::Derivation::Severity::Error,

					"Warning" => Hosted::Derivation::Severity::Warning,

					_ => Hosted::Derivation::Severity::Note,
				},
				Each.Code.as_str(),
				Each.Message.as_str(),
				Each.Subject.as_deref(),
			)
		})
		.collect();
}

/// Render the canonical `Land.Certificate/1` provenance document.
pub fn Certificate_Text(
	Input:&super::Derive::Input,

	Output:&Output,

	Outputs:&[(&str, &str)],
) -> String {
	let Key = Hosted::Derivation::Machine::New()
		.Key_Of::<Domain>(Input)
		.unwrap_or_else(|_| Hosted::Derivation::Key(String::new()));

	let mut Certificate =
		Hosted::Provenance::Emit::Draft(&Provenance_Generator(), &Key, &[]);

	Stamp(Input, Output, Outputs, &mut Certificate);

	Hosted::Provenance::Emit::JSON(&Certificate)
		.unwrap_or_else(|_| String::from("{}\n"))
}

/// Fill the engine certificate with the same fields as the committed one.
pub fn Stamp_Provenance(
	Input:&super::Derive::Input,

	Output:&Output,

	Certificate:&mut Hosted::Derivation::Certificate,
) {
	let Rust_Text = Rust(Output);

	Stamp(
		Input,
		Output,
		&[(Language_Associations_Rust_Path, Rust_Text.as_str())],
		Certificate,
	);
}

/// Build the generated Rust table and certificate artifacts under `Input.Root`.
pub fn Artifacts(
	Input:&super::Derive::Input,

	Output:&Output,
) -> Vec<Hosted::Derivation::Artifact> {
	let Rust_Text = Rust(Output);

	let Certificate_Text = Certificate_Text(
		Input,
		Output,
		&[(Language_Associations_Rust_Path, Rust_Text.as_str())],
	);

	vec![
		Hosted::Derivation::Artifact::New(
			Input.Root.join(Language_Associations_Rust_Path),
			Rust_Text,
		),
		Hosted::Derivation::Artifact::New(
			Input.Root.join(Language_Associations_Certificate_Path),
			Certificate_Text,
		),
	]
}

use bbtree::unsync::BBTreeMap;
