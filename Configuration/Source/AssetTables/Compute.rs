//! # AssetTables::Compute: project MIME and theme rows into typed tables
//!
//! ## Contract
//!
//! - `Fn(&InputFacts) -> Result<Output, String>`: projects
//!   `Hosted::MIME::FromExtension::ROWS` into typed `MIMERow`s in table order,
//!   attaching the explicit `Cacheable` and `AssetRequest` policy flags, then
//!   walks the built-in extensions with theme contributions in ascending
//!   extension-id and manifest order and resolves each `%key%` label through
//!   the extension's `package.nls.json`.
//! - Refuses a MIME row that is not a non-empty lowercase extension, a
//!   duplicate extension, or a policy extension absent from the shared MIME
//!   table, so a generated table can never silently drop a policy row.
//! - Label resolution mirrors the Sky fallback: a `%key%` label resolves to the
//!   NLS string when present, otherwise to the theme id; a literal label stays
//!   as written; an empty label falls back to the theme id.
//! - `Digest_Of`: length-prefixed SHA-256 over the canonical table rows
//!   (`M`/`T`), independent of the digest field itself.
//! - A theme extension without a readable label table whose labels are
//!   placeholders becomes a sorted `Note` finding; only `Error` findings fail
//!   the gate.
//!
//! ## Limits
//!
//! - MIME types are not authored here: they come from the single
//!   `Hosted::MIME::FromExtension::ROWS` table. Only the two policy flag lists
//!   are explicit product policy, and they are consumed through the generated
//!   typed table by Mountain.
//! - Theme rows are the built-in contribution facts only; marketplace and user
//!   extension themes still arrive through the extension registry.

use std::collections::BTreeSet;

use super::{
	Facts::{InputFacts, ManifestExtension},
	Model::{Counts, Finding, MIMERow, Output, Output_Schema, ThemeRow},
};

/// Extensions whose responses the `land://` static-asset cache may retain.
///
/// Explicit policy rows: every name must exist in
/// `Hosted::MIME::FromExtension::ROWS`. The list preserves the cache's
/// historical scope (images, fonts, CSS and JavaScript only).
pub const Cacheable_Extensions:&[&str] = &[
	"css", "js", "png", "jpg", "jpeg", "gif", "svg", "woff", "woff2", "ttf",
	"eot", "ico",
];

/// Extensions treated as asset requests when an upstream dev server answers
/// with an HTML error page.
///
/// Explicit policy rows: every name must exist in
/// `Hosted::MIME::FromExtension::ROWS`.
pub const Asset_Request_Extensions:&[&str] = &[
	"js", "mjs", "cjs", "json", "map", "css", "wasm", "svg", "png", "woff",
	"woff2", "ttf", "otf",
];

fn Push_Part(Buffer:&mut Vec<u8>, Text:&str) {
	Buffer.extend_from_slice(&(Text.len() as u64).to_le_bytes());

	Buffer.extend_from_slice(Text.as_bytes());
}

fn Bool_Text(Value:bool) -> &'static str {
	match Value {
		true => "true",

		false => "false",
	}
}

/// Length-prefixed SHA-256 of the canonical typed tables.
pub fn Digest_Of(Output:&Output) -> String {
	let mut Buffer:Vec<u8> = Vec::new();

	Push_Part(&mut Buffer, Output.Schema.as_str());

	for Row in &Output.MIME {
		Push_Part(
			&mut Buffer,
			&format!(
				"M\t{}\t{}\t{}\t{}\t{}",
				Row.Extension,
				Row.MediaType,
				Row.Bare,
				Bool_Text(Row.Cacheable),
				Bool_Text(Row.AssetRequest)
			),
		);
	}

	for Row in &Output.Themes {
		Push_Part(
			&mut Buffer,
			&format!(
				"T\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
				Row.ExtensionID,
				Row.Publisher,
				Row.Name,
				Row.Directory,
				Row.Kind,
				Row.ID,
				Row.Label,
				Row.RawLabel,
				Row.Path,
				Row.UITheme
			),
		);
	}

	Hosted::Digest::Bytes::Fn(&Buffer)
}

/// Whether `Extension` is one of the explicit policy rows.
fn Listed(Policy:&[&str], Extension:&str) -> bool {
	Policy.iter().any(|Each| Each.eq_ignore_ascii_case(Extension))
}

/// Publisher and extension name derived from a contribution fact row.
fn Extension_Parts(ID:&str, Directory:&str) -> (String, String) {
	match ID.split_once('.') {
		Some((Publisher, Name))
			if !Publisher.is_empty() && !Name.is_empty() =>
		{
			(Publisher.to_string(), Name.to_string())
		},

		_ => (String::from("vscode"), Directory.to_string()),
	}
}

/// Resolve one manifest label exactly like the Sky theme fallback.
pub fn Localize_Label(
	Raw:&str,

	ID:&str,

	NLS:Option<&serde_json::Value>,
) -> String {
	let Placeholder = Raw.len() > 2
		&& Raw.starts_with('%')
		&& Raw.ends_with('%')
		&& Raw[1..Raw.len() - 1]
			.chars()
			.all(|Each| Each != '\n' && Each != '\r');

	if Placeholder {
		let Key = &Raw[1..Raw.len() - 1];

		if let Some(Value) =
			NLS.and_then(|Each| Each.get(Key)).and_then(|Each| Each.as_str())
		{
			return Value.to_string();
		}

		return ID.to_string();
	}

	if !Raw.is_empty() { Raw.to_string() } else { ID.to_string() }
}

/// Whether a label is a `%key%` placeholder.
fn Is_Placeholder(Raw:&str) -> bool {
	Raw.len() > 2 && Raw.starts_with('%') && Raw.ends_with('%')
}

/// Project the facts into the typed MIME and theme tables.
pub fn Fn(Facts:&InputFacts) -> Result<Output, String> {
	let mut Findings:Vec<Finding> = Vec::new();

	let mut MIME:Vec<MIMERow> = Vec::new();

	let mut Seen:BTreeSet<String> = BTreeSet::new();

	for Row in Hosted::MIME::FromExtension::ROWS {
		let (Extension, MediaType) = *Row;

		let Lower = Extension.to_ascii_lowercase();

		if Lower.is_empty() || Extension != Lower.as_str() {
			return Err(format!(
				"asset-table MIME extension `{Extension}` must be non-empty lowercase ASCII"
			));
		}

		if !Seen.insert(Lower.clone()) {
			return Err(format!(
				"asset-table MIME extension `{Extension}` is duplicated in Hosted::MIME::FromExtension::ROWS"
			));
		}

		MIME.push(MIMERow {
			Extension:Lower,

			MediaType:MediaType.to_string(),

			Bare:Hosted::MIME::Bare::Fn(MediaType).to_string(),

			Cacheable:Listed(Cacheable_Extensions, Extension),

			AssetRequest:Listed(Asset_Request_Extensions, Extension),
		});
	}

	for Policy in
		Cacheable_Extensions.iter().chain(Asset_Request_Extensions.iter())
	{
		if !MIME.iter().any(|Row| Row.Extension.eq_ignore_ascii_case(Policy)) {
			return Err(format!(
				"asset-table policy extension `{Policy}` is not in Hosted::MIME::FromExtension::ROWS"
			));
		}
	}

	let mut Extensions:Vec<&ManifestExtension> = Facts
		.Contributions
		.Extensions
		.iter()
		.filter(|Each| !Each.Themes.is_empty())
		.collect();

	Extensions.sort_by(|A, B| A.ID.cmp(&B.ID));

	let mut Themes:Vec<ThemeRow> = Vec::new();

	let mut Theme_Extensions:usize = 0;

	for Extension in Extensions {
		Theme_Extensions += 1;

		let (Publisher, Name) =
			Extension_Parts(&Extension.ID, &Extension.Directory);

		let NLS:Option<serde_json::Value> = Facts
			.NLS
			.get(&Extension.Directory)
			.and_then(|Each| Each.as_deref())
			.and_then(|Text| {
				serde_json::from_str::<serde_json::Value>(Text).ok()
			});

		if NLS.is_none()
			&& Extension.Themes.iter().any(|Theme| Is_Placeholder(&Theme.Label))
		{
			Findings.push(Finding {
				Severity:String::from("Note"),
				Code:String::from("MissingNLS"),
				Message:format!(
					"theme extension `{}` ships no readable package.nls.json; placeholder labels fall back to theme ids",

					Extension.Directory
				),
				Subject:Some(Extension.Directory.clone()),
			});
		}

		for Theme in &Extension.Themes {
			Themes.push(ThemeRow {
				ExtensionID:Extension.ID.clone(),

				Publisher:Publisher.clone(),

				Name:Name.clone(),

				Directory:Extension.Directory.clone(),

				Kind:Theme.Kind.clone(),

				ID:Theme.ID.clone(),

				Label:Localize_Label(&Theme.Label, &Theme.ID, NLS.as_ref()),

				RawLabel:Theme.Label.clone(),

				Path:Theme.Path.clone(),

				UITheme:Theme.UITheme.clone(),
			});
		}
	}

	let Counts = Counts {
		MIME:MIME.len(),

		Themes:Themes.len(),

		ThemeExtensions:Theme_Extensions,

		Cacheable:MIME.iter().filter(|Row| Row.Cacheable).count(),

		AssetRequest:MIME.iter().filter(|Row| Row.AssetRequest).count(),
	};

	let mut Output = Output {
		Schema:String::from(Output_Schema),

		Digest:String::new(),

		MIME,

		Themes,

		Counts,

		Findings,

		Absent_Optional_Inputs:Facts.Absent_Optional_Inputs.clone(),

		Inputs:Facts.Inputs.clone(),
	};

	Output.Digest = Digest_Of(&Output);

	Ok(Output)
}
