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

use bbtree::unsync::BBTreeSet;

use super::{
	Facts::{Editor_Extensions_Path, InputFacts, ManifestExtension},
	Model::{
		AssetRow,
		Counts,
		Finding,
		GalleryRow,
		IconRow,
		MIMERow,
		Output,
		Output_Schema,
		ThemeRow,
	},
};

/// Extensions whose responses the `land://` static-asset cache may retain.
///
/// Explicit policy rows: every name must exist in
/// `Hosted::MIME::FromExtension::ROWS`. The list preserves the cache's
/// historical scope (images, fonts, CSS and JavaScript only).
pub const Cacheable_Extensions: &[&str] = &[
	"css", "js", "png", "jpg", "jpeg", "gif", "svg", "woff", "woff2", "ttf",

	"eot", "ico",
];

/// Extensions treated as asset requests when an upstream dev server answers
/// with an HTML error page.
///
/// Explicit policy rows: every name must exist in
/// `Hosted::MIME::FromExtension::ROWS`.
pub const Asset_Request_Extensions: &[&str] = &[
	"js", "mjs", "cjs", "json", "map", "css", "wasm", "svg", "png", "woff",

	"woff2", "ttf", "otf",
];

fn Push_Part(Buffer: &mut Vec<u8>, Text: &str) {

	Buffer.extend_from_slice(&(Text.len() as u64).to_le_bytes());

	Buffer.extend_from_slice(Text.as_bytes());
}

fn Bool_Text(Value: bool) -> &'static str {

	match Value {
		true => "true",

		false => "false",
	}
}

/// Length-prefixed SHA-256 of the canonical typed tables.
pub fn Digest_Of(Output: &Output) -> String {

	let mut Buffer: Vec<u8> = Vec::new();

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

	for Row in &Output.Icons {
		Push_Part(
			&mut Buffer,

			&format!(
				"I\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",

				Row.Key,

				Row.Label,

				Row.Source,

				Row.Accent,

				Row.MarkFill,

				Row.MarkOpacity,

				Row.CodeIcon,

				Row.TitlebarDark,

				Row.TitlebarLight
			),
		);
	}

	for Row in &Output.Assets {
		Push_Part(
			&mut Buffer,

			&format!(
				"A\t{}\t{}\t{}\t{}\t{}\t{}",

				Row.Path,

				Row.Kind,

				Row.Bytes,

				Row.SHA256,

				Bool_Text(Row.Present),

				Row.Consumers.join(",")
			),
		);
	}

	for Row in &Output.Gallery {
		Push_Part(
			&mut Buffer,

			&format!("G\t{}\t{}\t{}", Row.Key, Row.Value, Row.Consumer),
		);
	}

	Hosted::Digest::Bytes::Fn(&Buffer)
}

/// Whether `Extension` is one of the explicit policy rows.
fn Listed(Policy: &[&str], Extension: &str) -> bool {

	Policy.iter().any(|Each| Each.eq_ignore_ascii_case(Extension))
}

/// Publisher and extension name derived from a contribution fact row.
fn Extension_Parts(ID: &str, Directory: &str) -> (String, String) {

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
	Raw: &str,

	ID: &str,

	NLS: Option<&serde_json::Value>,
) -> String {

	if Raw.len() > 2
		&& Raw.starts_with('%')

		&& Raw.ends_with('%')

		&& Raw[1..Raw.len() - 1]
			.chars()
			.all(|Each| Each != '\n' && Each != '\r')

	{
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
fn Is_Placeholder(Raw: &str) -> bool {

	Raw.len() > 2 && Raw.starts_with('%') && Raw.ends_with('%')
}

/// Project the facts into the typed MIME and theme tables.
pub fn Fn(Facts: &InputFacts) -> Result<Output, String> {

	let mut Findings: Vec<Finding> = Vec::new();

	let mut MIME: Vec<MIMERow> = Vec::new();

	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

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
			Extension: Lower,

			MediaType: MediaType.to_string(),

			Bare: Hosted::MIME::Bare::Fn(MediaType).to_string(),

			Cacheable: Listed(Cacheable_Extensions, Extension),

			AssetRequest: Listed(Asset_Request_Extensions, Extension),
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

	let mut Extensions: Vec<&ManifestExtension> = Facts
		.Contributions
		.Extensions
		.iter()
		.filter(|Each| !Each.Themes.is_empty())
		.collect();

	Extensions.sort_by(|A, B| A.ID.cmp(&B.ID));

	let mut Themes: Vec<ThemeRow> = Vec::new();

	let mut Theme_Extensions: usize = 0;

	for Extension in Extensions {
		Theme_Extensions += 1;

		let (Publisher, Name) =
			Extension_Parts(&Extension.ID, &Extension.Directory);

		let NLS: Option<serde_json::Value> = Facts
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
				ExtensionID: Extension.ID.clone(),

				Publisher: Publisher.clone(),

				Name: Name.clone(),

				Directory: Extension.Directory.clone(),

				Kind: Theme.Kind.clone(),

				ID: Theme.ID.clone(),

				Label: Localize_Label(&Theme.Label, &Theme.ID, NLS.as_ref()),

				RawLabel: Theme.Label.clone(),

				Path: Theme.Path.clone(),

				UITheme: Theme.UITheme.clone(),
			});
		}
	}

	let mut Icons: Vec<IconRow> = Vec::new();

	for Variant in ::Icon::Variant::IconVariant::All {
		Icons.push(IconRow {
			Key: Variant.Key().to_string(),

			Label: Variant.Label().to_string(),

			Source: format!(
				"{}/{}",

				super::Facts::Icon_Source_Directory,

				Variant.Source_File()
			),

			Accent: Variant.Accent().to_string(),

			MarkFill: Variant.Mark_Fill().to_string(),

			MarkOpacity: Variant.Mark_Opacity().to_string(),

			CodeIcon: Icon::Workbench::Code_Icon_File.to_string(),

			TitlebarDark: Icon::Workbench::Titlebar_Dark_File.to_string(),

			TitlebarLight: Icon::Workbench::Titlebar_Light_File.to_string(),
		});
	}

	let Assets: Vec<AssetRow> = Facts.Assets.clone();

	let Gallery: Vec<GalleryRow> = Facts.Gallery.clone();

	// Drift check: every declared asset must exist and have at least one
	// consumer; every icon variant and theme row must resolve to a declared
	// asset that exists.
	for Asset in &Assets {
		if !Asset.Present {
			Findings.push(Finding {
				Severity: String::from("Error"),
				Code: String::from("MissingAsset"),
				Message: format!(
					"declared asset `{}` ({}) does not exist",

					Asset.Path, Asset.Kind
				),
				Subject: Some(Asset.Path.clone()),
			});
		}

		if Asset.Consumers.is_empty() {
			Findings.push(Finding {
				Severity: String::from("Error"),
				Code: String::from("UnconsumedAsset"),
				Message: format!(
					"declared asset `{}` ({}) has no consumer",

					Asset.Path, Asset.Kind
				),
				Subject: Some(Asset.Path.clone()),
			});
		}
	}

	for Icon in &Icons {
		if ::Icon::Variant::IconVariant::From_Key(&Icon.Key).is_none() {
			Findings.push(Finding {
				Severity: String::from("Error"),
				Code: String::from("UnknownVariant"),
				Message: format!(
					"icon variant `{}` is not resolvable",

					Icon.Key
				),
				Subject: Some(Icon.Key.clone()),
			});
		}

		if !Assets.iter().any(|Asset| {
			Asset.Path == Icon.Source
				&& Asset.Kind == "icon-source"
				&& Asset.Present
		}) {
			Findings.push(Finding {
				Severity: String::from("Error"),
				Code: String::from("MissingVariantSource"),
				Message: format!(
					"icon variant `{}` references missing art source `{}`",

					Icon.Key, Icon.Source
				),
				Subject: Some(Icon.Source.clone()),
			});
		}
	}

	for Theme in &Themes {
		let Expected = format!(
			"{}/{}/{}",

			Editor_Extensions_Path,

			Theme.Directory,

			Theme.Path.trim_start_matches("./")
		);

		let Declared = Assets.iter().any(|Asset| {
			Asset.Path == Expected
				&& Asset.Kind == "theme-file"
				&& Asset.Present
		});

		if !Declared {
			Findings.push(Finding {
				Severity: String::from("Error"),
				Code: String::from("MissingThemeAsset"),
				Message: format!(
					"theme `{}` references missing file `{}`",

					Theme.ID, Expected
				),
				Subject: Some(Expected),
			});
		}
	}

	if Gallery.len() < super::Facts::Gallery_Keys.len()

		|| Gallery.iter().any(|Row| Row.Value.trim().is_empty())

	{
		Findings.push(Finding {
			Severity: String::from("Error"),
			Code: String::from("MissingGallery"),
			Message: String::from(
				"product document is missing a non-empty extensionsGallery row",
			),
			Subject: Some(String::from(super::Facts::Gallery_Product_Path)),
		});
	}

	let Counts = Counts {
		MIME: MIME.len(),

		Themes: Themes.len(),

		ThemeExtensions: Theme_Extensions,

		Cacheable: MIME.iter().filter(|Row| Row.Cacheable).count(),

		AssetRequest: MIME.iter().filter(|Row| Row.AssetRequest).count(),

		Icons: Icons.len(),

		Assets: Assets.len(),

		Gallery: Gallery.len(),
	};

	let mut Output = Output {
		Schema: String::from(Output_Schema),

		Digest: String::new(),

		MIME,

		Themes,

		Icons,

		Assets,

		Gallery,

		Counts,

		Findings,

		Absent_Optional_Inputs: Facts.Absent_Optional_Inputs.clone(),

		Inputs: Facts.Inputs.clone(),
	};

	Output.Digest = Digest_Of(&Output);

	Ok(Output)
}
