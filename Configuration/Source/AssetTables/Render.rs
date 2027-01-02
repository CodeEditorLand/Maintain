//! # AssetTables::Render: deterministic Rust/TypeScript projections and certificate
//!
//! ## Contract
//!
//! - `Rust(&Output)`: renders the typed MIME, theme, icon, asset and gallery
//!   rows into `Element/Mountain/Configuration/Generated/Asset/Tables.rs` with
//!   the producer banner, schema tag, table digest, row counts, one shared
//!   `STRINGS` pool, numeric column tuples and const builders for the `'static`
//!   row tables (`MIME_ROWS`, `THEME_ROWS`, `ICON_ROWS`, `ASSET_ROWS`,
//!   `GALLERY_ROWS`) preserving their row types and order. Deterministic: no
//!   timestamps, stable row order, trailing newline.
//! - `TypeScript(&Output)`: renders the typed built-in theme rows into
//!   `Element/Sky/Source/Generated/Asset/Themes.ts` (`THEME_SCHEMA`,
//!   `THEME_DIGEST`, `THEME_COUNT`, `ThemeRow`, `THEME_ROWS`) as one shared
//!   string pool plus numeric row columns decoded by a `.map`, so the Sky
//!   fallback never reads or parses a theme manifest at runtime.
//! - `Certificate_Text`: renders the canonical `Land.Certificate/1` document
//!   with the engine base key, input/output digests, computed invariants and
//!   metadata. `Inputs` lists only digested `File` rows; optional label tables
//!   absent from the pinned editor are attested by path under the
//!   `AbsentOptionalInputs` metadata key instead of a `Missing` digest row.
//! - `Stamp` / `Stamp_Provenance`: fill the engine certificate with the same
//!   provenance fields so `Outcome.Certificate` equals the committed
//!   certificate.
//! - `Artifacts`: the generated Rust table, the generated TypeScript table and
//!   their `.certificate.json`.
//!
//! ## Limits
//!
//! - Rendering only; writes happen through `Hosted::Derivation::Machine::Emit`.
//! - The generated files are data, not logic: Mountain and Sky own the matching
//!   semantics over these tables.

use std::fmt::Write as _;

use ::AssetTables::{
	Compute,
	Model::{Counts, Output, Output_Schema},
};

use super::Derive::Domain;

/// Stable domain id of the asset-table derivation.
pub const Asset_Tables_Domain_ID: &str = "Maintain.AssetTables";

/// Semantic version of the asset-table derivation.
pub const Asset_Tables_Version: &str = "asset-tables/2";

/// Producer name carried by the generated banners and certificate.
pub const Asset_Tables_Generator: &str = "Maintain AssetTables";

/// Exact regeneration command recorded in the certificate and ledger.
pub const Asset_Tables_Regen: &str = "cargo run -q -p Maintain -- AssetTables";

/// Repository-relative path of the generated Rust MIME table.
pub const Asset_Tables_Rust_Path: &str =
	"Element/Mountain/Configuration/Generated/Asset/Tables.rs";

/// Repository-relative path of the generated TypeScript theme table.
pub const Asset_Tables_TypeScript_Path: &str =
	"Element/Sky/Source/Generated/Asset/Themes.ts";

/// Repository-relative path of the generated certificate.
pub const Asset_Tables_Certificate_Path: &str =
	"Element/Mountain/Configuration/Generated/Asset/Tables.certificate.json";

/// Source note carried by the generated Rust table.
pub const Asset_Tables_Rust_Source: &str = "Source: Substrate/Hosted/Source/MIME/FromExtension.rs + Target/Knowledge.redb (Store::Upstream::Contribution* rows) + Element/Mountain/app-icon*.svg + theme files + Element/Sky/Public/product.json";

/// Source note carried by the generated TypeScript table.
pub const Asset_Tables_TypeScript_Source: &str = "Source: Target/Knowledge.redb (Store::Upstream::Contribution* rows) + Dependency/Microsoft/Dependency/Editor/extensions/*/package.nls.json";

/// Typed provenance identity of the generated asset tables.
pub fn Generator() -> Hosted::Provenance::Emit::Generator {
	Hosted::Provenance::Emit::Generator::New(
		Asset_Tables_Generator,
		Asset_Tables_Version,
		Asset_Tables_Domain_ID,
		Asset_Tables_Regen,
	)
}

fn Rust_Str(Text: &str) -> String { format!("{:?}", Text) }

fn TypeScript_Str(Text: &str) -> String {
	serde_json::to_string(Text).unwrap_or_else(|_| String::from("\"\""))
}

/// Intern one string in the shared generated theme pool, returning its index.
fn Intern(
	Pool: &mut Vec<String>,

	Index: &mut BBTreeMap<String, usize>,

	Text: &str,
) -> usize {
	if let Some(At) = Index.get(Text) {
		return *At;
	}

	let At = Pool.len();

	Pool.push(Text.to_string());

	Index.insert(Text.to_string(), At);

	At
}

/// Render the generated Rust asset tables.
pub fn Rust(Output: &Output) -> String {
	let mut Counts_Text = String::new();

	let Counts {
		MIME,

		Themes,

		ThemeExtensions,

		Cacheable,

		AssetRequest,

		Icons,

		Assets,

		Gallery,
	} = Output.Counts;

	let _ = writeln!(Counts_Text, "\tMIME:{MIME},");

	let _ = writeln!(Counts_Text, "\tThemes:{Themes},");

	let _ = writeln!(Counts_Text, "\tThemeExtensions:{ThemeExtensions},");

	let _ = writeln!(Counts_Text, "\tCacheable:{Cacheable},");

	let _ = writeln!(Counts_Text, "\tAssetRequest:{AssetRequest},");

	let _ = writeln!(Counts_Text, "\tIcons:{Icons},");

	let _ = writeln!(Counts_Text, "\tAssets:{Assets},");

	let _ = writeln!(Counts_Text, "\tGallery:{Gallery},");

	let mut Pool: Vec<String> = Vec::new();

	let mut Index: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut MIME_Columns = String::new();

	for Row in &Output.MIME {
		let Extension = Intern(&mut Pool, &mut Index, &Row.Extension);

		let MediaType = Intern(&mut Pool, &mut Index, &Row.MediaType);

		let Bare = Intern(&mut Pool, &mut Index, &Row.Bare);

		let _ = writeln!(
			MIME_Columns,
			"\t({Extension}, {MediaType}, {Bare}, {}, {}),",
			Row.Cacheable, Row.AssetRequest
		);
	}

	let mut Icon_Columns = String::new();

	for Row in &Output.Icons {
		let Key = Intern(&mut Pool, &mut Index, &Row.Key);

		let Label = Intern(&mut Pool, &mut Index, &Row.Label);

		let Source = Intern(&mut Pool, &mut Index, &Row.Source);

		let Accent = Intern(&mut Pool, &mut Index, &Row.Accent);

		let MarkFill = Intern(&mut Pool, &mut Index, &Row.MarkFill);

		let MarkOpacity = Intern(&mut Pool, &mut Index, &Row.MarkOpacity);

		let CodeIcon = Intern(&mut Pool, &mut Index, &Row.CodeIcon);

		let TitlebarDark = Intern(&mut Pool, &mut Index, &Row.TitlebarDark);

		let TitlebarLight = Intern(&mut Pool, &mut Index, &Row.TitlebarLight);

		let _ = writeln!(
			Icon_Columns,
			"\t({Key}, {Label}, {Source}, {Accent}, {MarkFill}, {MarkOpacity}, {CodeIcon}, {TitlebarDark}, {TitlebarLight}),"
		);
	}

	let mut Asset_Columns = String::new();

	let mut Consumer_Sets: Vec<Vec<usize>> = Vec::new();

	let mut Consumer_Index: BBTreeMap<Vec<usize>, usize> = BBTreeMap::new();

	for Row in &Output.Assets {
		let Path = Intern(&mut Pool, &mut Index, &Row.Path);

		let Kind = Intern(&mut Pool, &mut Index, &Row.Kind);

		let SHA256 = Intern(&mut Pool, &mut Index, &Row.SHA256);

		let mut Consumers: Vec<usize> = Vec::new();

		for Consumer in &Row.Consumers {
			Consumers.push(Intern(&mut Pool, &mut Index, Consumer));
		}

		let Set = match Consumer_Index.get(&Consumers).copied() {
			Some(At) => At,

			None => {
				let At = Consumer_Sets.len();

				Consumer_Sets.push(Consumers.clone());

				Consumer_Index.insert(Consumers, At);

				At
			},
		};

		let _ = writeln!(
			Asset_Columns,
			"\t({Path}, {Kind}, {}, {SHA256}, {}, {Set}),",
			Row.Bytes, Row.Present
		);
	}

	let mut Gallery_Columns = String::new();

	for Row in &Output.Gallery {
		let Key = Intern(&mut Pool, &mut Index, &Row.Key);

		let Value = Intern(&mut Pool, &mut Index, &Row.Value);

		let Consumer = Intern(&mut Pool, &mut Index, &Row.Consumer);

		let _ = writeln!(Gallery_Columns, "\t({Key}, {Value}, {Consumer}),");
	}

	let mut Theme_Columns = String::new();

	for Row in &Output.Themes {
		let ExtensionID = Intern(&mut Pool, &mut Index, &Row.ExtensionID);

		let Publisher = Intern(&mut Pool, &mut Index, &Row.Publisher);

		let Name = Intern(&mut Pool, &mut Index, &Row.Name);

		let Directory = Intern(&mut Pool, &mut Index, &Row.Directory);

		let Kind = Intern(&mut Pool, &mut Index, &Row.Kind);

		let ID = Intern(&mut Pool, &mut Index, &Row.ID);

		let Label = Intern(&mut Pool, &mut Index, &Row.Label);

		let RawLabel = Intern(&mut Pool, &mut Index, &Row.RawLabel);

		let Path = Intern(&mut Pool, &mut Index, &Row.Path);

		let UITheme = Intern(&mut Pool, &mut Index, &Row.UITheme);

		let _ = writeln!(
			Theme_Columns,
			"\t({ExtensionID}, {Publisher}, {Name}, {Directory}, {Kind}, {ID}, {Label}, {RawLabel}, {Path}, {UITheme}),"
		);
	}

	let mut Strings = String::new();

	for Text in &Pool {
		let _ = writeln!(Strings, "\t{},", Rust_Str(Text));
	}

	let mut Consumer_Sets_Text = String::new();

	for Set in &Consumer_Sets {
		let Indices: Vec<String> =
			Set.iter().map(|At| format!("STRINGS[{At}]")).collect();

		let _ = writeln!(Consumer_Sets_Text, "\t&[{}],", Indices.join(", "));
	}

	let Schema = Rust_Str(&Output.Schema);

	let Digest = Rust_Str(&Output.Digest);

	let mut Header = String::from(
		"//! # Mountain::Generated::Asset::Tables: generated asset tables\n\
//!\n\
//! ## Contract\n\
//!\n\
//! - `SCHEMA`, `DIGEST` and `COUNTS`/`Counts`: schema tag, canonical table digest\n\
//!   and row counts of the generated tables.\n\
//! - `MIME_ROWS`, `THEME_ROWS`, `ICON_ROWS`, `ASSET_ROWS` and `GALLERY_ROWS`:\n\
//!   the typed tables built from one private shared `STRINGS` pool with const\n\
//!   builders in canonical row order.\n\
//!\n\
//! ## Limits\n\
//!\n\
//! - Data only; Mountain and Sky own the matching semantics over these tables.\n\
//! - Generated; edit the upstream inputs and regenerate with\n\
//!   `cargo run -q -p Maintain -- AssetTables`.\n",
	);

	Header.push_str(
		&Generator()
			.Code_Preamble(None, &[String::from(Asset_Tables_Rust_Source)]),
	);

	let MIME_Count = Output.MIME.len().to_string();

	let Icon_Count = Output.Icons.len().to_string();

	let Asset_Count = Output.Assets.len().to_string();

	let Gallery_Count = Output.Gallery.len().to_string();

	let Theme_Count = Output.Themes.len().to_string();

	::Generator::Render::Template::Fill(
		include_str!("Render/Rust.template"),
		&[
			("HEADER", Header.as_str()),
			("SCHEMA", Schema.as_str()),
			("DIGEST", Digest.as_str()),
			("COUNTS", Counts_Text.as_str()),
			("STRINGS", Strings.as_str()),
			("MIME_COLUMNS", MIME_Columns.as_str()),
			("THEME_COLUMNS", Theme_Columns.as_str()),
			("ICON_COLUMNS", Icon_Columns.as_str()),
			("ASSET_COLUMNS", Asset_Columns.as_str()),
			("GALLERY_COLUMNS", Gallery_Columns.as_str()),
			("ASSET_CONSUMER_SETS", Consumer_Sets_Text.as_str()),
			("MIME_COUNT", MIME_Count.as_str()),
			("THEME_COUNT", Theme_Count.as_str()),
			("ICON_COUNT", Icon_Count.as_str()),
			("ASSET_COUNT", Asset_Count.as_str()),
			("GALLERY_COUNT", Gallery_Count.as_str()),
		],
	)
}

/// Render the generated TypeScript theme table.
pub fn TypeScript(Output: &Output) -> String {
	let mut Pool: Vec<String> = Vec::new();

	let mut Index: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Rows = String::new();

	for Row in &Output.Themes {
		let ExtensionID = Intern(&mut Pool, &mut Index, &Row.ExtensionID);

		let Publisher = Intern(&mut Pool, &mut Index, &Row.Publisher);

		let Name = Intern(&mut Pool, &mut Index, &Row.Name);

		let Directory = Intern(&mut Pool, &mut Index, &Row.Directory);

		let Kind = Intern(&mut Pool, &mut Index, &Row.Kind);

		let ID = Intern(&mut Pool, &mut Index, &Row.ID);

		let Label = Intern(&mut Pool, &mut Index, &Row.Label);

		let RawLabel = Intern(&mut Pool, &mut Index, &Row.RawLabel);

		let Path = Intern(&mut Pool, &mut Index, &Row.Path);

		let UITheme = Intern(&mut Pool, &mut Index, &Row.UITheme);

		let _ = writeln!(
			Rows,
			"\t[{ExtensionID}, {Publisher}, {Name}, {Directory}, {Kind}, {ID}, {Label}, {RawLabel}, {Path}, {UITheme}],"
		);
	}

	let mut Strings = String::new();

	for Text in &Pool {
		let _ = writeln!(Strings, "\t{},", TypeScript_Str(Text));
	}

	let Schema = TypeScript_Str(&Output.Schema);

	let Digest = TypeScript_Str(&Output.Digest);

	let Count = Output.Themes.len().to_string();

	let Header = Generator()
		.Code_Preamble(None, &[String::from(Asset_Tables_TypeScript_Source)])
		.trim_end()
		.to_string()
		+ "\n";

	::Generator::Render::Template::Fill(
		include_str!("Render/TypeScript.template"),
		&[
			("HEADER", Header.as_str()),
			("SCHEMA", Schema.as_str()),
			("DIGEST", Digest.as_str()),
			("COUNT", Count.as_str()),
			("STRINGS", Strings.as_str()),
			("ROWS", Rows.as_str()),
		],
	)
}

/// Computed structural invariants of the typed tables.
pub fn Invariants(Output: &Output) -> Vec<Hosted::Certificate::Invariant> {
	use Hosted::Certificate::Invariant;

	let Digest_Ok = Compute::Digest_Of(Output) == Output.Digest;

	let Schema_Ok = Output.Schema == Output_Schema;

	let Counts_Ok = Output.Counts.MIME == Output.MIME.len()
		&& Output.Counts.Themes == Output.Themes.len()
		&& Output.Counts.Cacheable
			== Output.MIME.iter().filter(|Row| Row.Cacheable).count()
		&& Output.Counts.AssetRequest
			== Output.MIME.iter().filter(|Row| Row.AssetRequest).count()
		&& Output.Counts.Icons == Output.Icons.len()
		&& Output.Counts.Assets == Output.Assets.len()
		&& Output.Counts.Gallery == Output.Gallery.len();

	let MIME_Ok = !Output.MIME.is_empty()
		&& Output.MIME.iter().all(|Row| {
			!Row.Extension.is_empty()
				&& Row.Extension == Row.Extension.to_ascii_lowercase()
				&& !Row.MediaType.is_empty()
				&& !Row.Bare.is_empty()
				&& Row.MediaType.starts_with(Row.Bare.as_str())
		});

	let Themes_Ok = Output.Themes.iter().all(|Row| {
		!Row.ExtensionID.is_empty()
			&& !Row.Publisher.is_empty()
			&& !Row.Name.is_empty()
			&& !Row.Directory.is_empty()
			&& matches!(
				Row.Kind.as_str(),
				"theme" | "iconTheme" | "productIconTheme"
			)
			&& !Row.ID.is_empty()
	}) && Output
		.Themes
		.windows(2)
		.all(|Pair| Pair[0].ExtensionID <= Pair[1].ExtensionID);

	let Theme_Extensions = {
		let mut Seen: Vec<&str> = Vec::new();

		for Row in &Output.Themes {
			if !Seen.contains(&Row.ExtensionID.as_str()) {
				Seen.push(Row.ExtensionID.as_str());
			}
		}

		Seen.len()
	};

	let Counts_Themes_Ok = Output.Counts.ThemeExtensions == Theme_Extensions;

	let mut Icon_Keys: BBTreeSet<&str> = BBTreeSet::new();

	let Icons_Ok = !Output.Icons.is_empty()
		&& Output.Icons.iter().all(|Row| {
			::Icon::Variant::IconVariant::From_Key(&Row.Key).is_some()
				&& Row.Key == Row.Key.to_ascii_lowercase()
				&& !Row.Label.is_empty()
				&& !Row.Source.is_empty()
				&& !Row.CodeIcon.is_empty()
				&& !Row.TitlebarDark.is_empty()
				&& !Row.TitlebarLight.is_empty()
				&& Icon_Keys.insert(Row.Key.as_str())
		});

	let Assets_Ok = !Output.Assets.is_empty()
		&& Output.Assets.iter().all(|Row| {
			!Row.Path.is_empty()
				&& !Row.Kind.is_empty()
				&& !Row.Consumers.is_empty()
				&& Row.Present
				&& Row.SHA256.len() == 64
		})
		&& Output.Assets.windows(2).all(|Pair| Pair[0].Path < Pair[1].Path);

	let Gallery_Ok = !Output.Gallery.is_empty()
		&& Output
			.Gallery
			.iter()
			.all(|Row| !Row.Key.is_empty() && !Row.Value.is_empty());

	let Graph_Ok = Icons_Ok && Assets_Ok && Gallery_Ok;

	vec![
		Invariant {
			ID: String::from("Schema"),

			Ok: Schema_Ok,

			Detail: Output.Schema.clone(),
		},
		Invariant {
			ID: String::from("Digest"),

			Ok: Digest_Ok,

			Detail: Output.Digest.clone(),
		},
		Invariant {
			ID: String::from("Counts"),

			Ok: Counts_Ok && Counts_Themes_Ok,

			Detail: format!(
				"mime={} themes={} themeExtensions={} cacheable={} assetRequest={}",
				Output.Counts.MIME,
				Output.Counts.Themes,
				Output.Counts.ThemeExtensions,
				Output.Counts.Cacheable,
				Output.Counts.AssetRequest
			),
		},
		Invariant {
			ID: String::from("Tables"),

			Ok: MIME_Ok && Themes_Ok,

			Detail: format!(
				"mime={} themes={} themeExtensions={} mimeValid={MIME_Ok} themesValid={Themes_Ok}",
				Output.MIME.len(),
				Output.Themes.len(),
				Theme_Extensions
			),
		},
		Invariant {
			ID: String::from("Graph"),

			Ok: Graph_Ok,

			Detail: format!(
				"icons={} assets={} gallery={} iconsValid={Icons_Ok} assetsValid={Assets_Ok} galleryValid={Gallery_Ok}",
				Output.Icons.len(),
				Output.Assets.len(),
				Output.Gallery.len()
			),
		},
	]
}

/// Fill the canonical provenance fields from the typed output.
pub fn Stamp(
	_Input: &super::Derive::Input,

	Output: &Output,

	Outputs: &[(&str, &str)],

	Certificate: &mut Hosted::Derivation::Certificate,
) {
	Hosted::Provenance::Emit::Attach(&Generator(), Certificate);

	Certificate.Inputs = Output
		.Inputs
		.iter()
		.map(|Each| {
			Hosted::Certificate::DigestRow {
				Path: Each.Path.clone(),
				Kind: Each.Kind.clone(),
				SHA256: Each.SHA256.clone(),
				Bytes: Each.Bytes,
				Policy: String::new(),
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
		String::from("AbsentOptionalInputs"),
		serde_json::to_value(&Output.Absent_Optional_Inputs)
			.unwrap_or(serde_json::Value::Null),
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
				Asset_Tables_Domain_ID,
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

	Hosted::Certificate::Canonicalize(Certificate);
}

/// Render the canonical `Land.Certificate/1` provenance document.
pub fn Certificate_Text(
	Input: &super::Derive::Input,

	Output: &Output,

	Outputs: &[(&str, &str)],
) -> String {
	let Key = Hosted::Derivation::Machine::New()
		.Key_Of::<Domain>(Input)
		.unwrap_or_else(|_| Hosted::Derivation::Key(String::new()));

	let mut Certificate =
		Hosted::Provenance::Emit::Draft(&Generator(), &Key, &[]);

	Stamp(Input, Output, Outputs, &mut Certificate);

	Hosted::Provenance::Emit::JSON(&Certificate)
		.unwrap_or_else(|_| String::from("{}\n"))
}

/// Fill the engine certificate with the same fields as the committed one.
pub fn Stamp_Provenance(
	Input: &super::Derive::Input,

	Output: &Output,

	Certificate: &mut Hosted::Derivation::Certificate,
) {
	let Rust_Text = Rust(Output);

	let TypeScript_Text = TypeScript(Output);

	Stamp(
		Input,
		Output,
		&[
			(Asset_Tables_Rust_Path, Rust_Text.as_str()),
			(Asset_Tables_TypeScript_Path, TypeScript_Text.as_str()),
		],
		Certificate,
	);
}

/// Build the generated Rust and TypeScript tables and certificate under
/// `Input.Root`.
pub fn Artifacts(
	Input: &super::Derive::Input,

	Output: &Output,
) -> Vec<Hosted::Derivation::Artifact> {
	let Rust_Text = Rust(Output);

	let TypeScript_Text = TypeScript(Output);

	let Certificate_Text = Certificate_Text(
		Input,
		Output,
		&[
			(Asset_Tables_Rust_Path, Rust_Text.as_str()),
			(Asset_Tables_TypeScript_Path, TypeScript_Text.as_str()),
		],
	);

	vec![
		Hosted::Derivation::Artifact::New(
			Input.Root.join(Asset_Tables_Rust_Path),
			Rust_Text,
		),
		Hosted::Derivation::Artifact::New(
			Input.Root.join(Asset_Tables_TypeScript_Path),
			TypeScript_Text,
		),
		Hosted::Derivation::Artifact::New(
			Input.Root.join(Asset_Tables_Certificate_Path),
			Certificate_Text,
		),
	]
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
