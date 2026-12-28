//! # AssetTables::Render: deterministic Rust/TypeScript projections and certificate
//!
//! ## Contract
//!
//! - `Rust(&Output)`: renders the typed MIME rows into
//!   `Element/Mountain/Configuration/Generated/Asset/Tables.rs` with the
//!   producer banner, schema tag, table digest, row counts and `'static`
//!   `MIME_ROWS` (`Extension`, `MediaType`, `Bare`, `Cacheable`,
//!   `AssetRequest`). Deterministic: no timestamps, stable row order, trailing
//!   newline.
//! - `TypeScript(&Output)`: renders the typed built-in theme rows into
//!   `Element/Sky/Source/Generated/Asset/Themes.ts` (`THEME_SCHEMA`,
//!   `THEME_DIGEST`, `THEME_COUNT`, `ThemeRow`, `THEME_ROWS`) so the Sky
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

use super::{
	Compute,
	Derive::Domain,
	Model::{Counts, MIMERow, Output, Output_Schema},
};

/// Stable domain id of the asset-table derivation.
pub const Asset_Tables_Domain_ID:&str = "Maintain.AssetTables";

/// Semantic version of the asset-table derivation.
pub const Asset_Tables_Version:&str = "asset-tables/2";

/// Producer name carried by the generated banners and certificate.
pub const Asset_Tables_Generator:&str = "Maintain AssetTables";

/// Exact regeneration command recorded in the certificate and ledger.
pub const Asset_Tables_Regen:&str = "cargo run -q -p Maintain -- AssetTables";

/// Repository-relative path of the generated Rust MIME table.
pub const Asset_Tables_Rust_Path:&str =
	"Element/Mountain/Configuration/Generated/Asset/Tables.rs";

/// Repository-relative path of the generated TypeScript theme table.
pub const Asset_Tables_TypeScript_Path:&str =
	"Element/Sky/Source/Generated/Asset/Themes.ts";

/// Repository-relative path of the generated certificate.
pub const Asset_Tables_Certificate_Path:&str =
	"Element/Mountain/Configuration/Generated/Asset/Tables.certificate.json";

/// Source note carried by the generated Rust table.
pub const Asset_Tables_Rust_Source:&str = "Source: Substrate/Hosted/Source/MIME/FromExtension.rs + Element/Rest/Generated/Fact/contributions.json + Element/Mountain/app-icon*.svg + theme files + Element/Sky/Public/product.json";

/// Source note carried by the generated TypeScript table.
pub const Asset_Tables_TypeScript_Source:&str = "Source: Element/Rest/Generated/Fact/contributions.json + Dependency/Microsoft/Dependency/Editor/extensions/*/package.nls.json";

/// Typed provenance identity of the generated asset tables.
pub fn Generator() -> Hosted::Provenance::Emit::Generator {

	Hosted::Provenance::Emit::Generator::New(
		Asset_Tables_Generator,

		Asset_Tables_Version,

		Asset_Tables_Domain_ID,

		Asset_Tables_Regen,
	)
}

fn Rust_Str(Text:&str) -> String { format!("{:?}", Text) }

fn TypeScript_Str(Text:&str) -> String {

	serde_json::to_string(Text).unwrap_or_else(|_| String::from("\"\""))
}

/// Render the generated Rust MIME table.
pub fn Rust(Output:&Output) -> String {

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

	let mut Rows = String::new();

	for Row in &Output.MIME {
		let MIMERow { Extension, MediaType, Bare, Cacheable, AssetRequest } =
			Row;

		let _ = writeln!(
			Rows,

			"\tMIMERow {{ Extension:{}, MediaType:{}, Bare:{}, Cacheable:{Cacheable}, AssetRequest:{AssetRequest} }},",

			Rust_Str(Extension),

			Rust_Str(MediaType),

			Rust_Str(Bare)
		);
	}

	let mut Icon_Rows = String::new();

	for Row in &Output.Icons {
		let _ = writeln!(
			Icon_Rows,

			"\tIconRow {{ Key:{}, Label:{}, Source:{}, Accent:{}, MarkFill:{}, MarkOpacity:{}, CodeIcon:{}, TitlebarDark:{}, TitlebarLight:{} }},",

			Rust_Str(&Row.Key),

			Rust_Str(&Row.Label),

			Rust_Str(&Row.Source),

			Rust_Str(&Row.Accent),

			Rust_Str(&Row.MarkFill),

			Rust_Str(&Row.MarkOpacity),

			Rust_Str(&Row.CodeIcon),

			Rust_Str(&Row.TitlebarDark),

			Rust_Str(&Row.TitlebarLight)
		);
	}

	let mut Asset_Rows = String::new();

	for Row in &Output.Assets {
		let Consumers = Row
			.Consumers
			.iter()
			.map(|Each| Rust_Str(Each))
			.collect::<Vec<String>>()
			.join(", ");

		let _ = writeln!(
			Asset_Rows,

			"\tAssetRow {{ Path:{}, Kind:{}, Bytes:{}, SHA256:{}, Present:{}, Consumers:&[{}] }},",

			Rust_Str(&Row.Path),

			Rust_Str(&Row.Kind),

			Row.Bytes,

			Rust_Str(&Row.SHA256),

			Row.Present,

			Consumers
		);
	}

	let mut Gallery_Rows = String::new();

	for Row in &Output.Gallery {
		let _ = writeln!(
			Gallery_Rows,

			"\tGalleryRow {{ Key:{}, Value:{}, Consumer:{} }},",

			Rust_Str(&Row.Key),

			Rust_Str(&Row.Value),

			Rust_Str(&Row.Consumer)
		);
	}

	let Schema = Rust_Str(&Output.Schema);

	let Digest = Rust_Str(&Output.Digest);

	let Header = Generator()
		.Code_Preamble(None, &[String::from(Asset_Tables_Rust_Source)]);

	crate::Render::Template::Fill(
		include_str!("Render/Rust.template"),

		&[
			("HEADER", Header.as_str()),

			("SCHEMA", Schema.as_str()),

			("DIGEST", Digest.as_str()),

			("COUNTS", Counts_Text.as_str()),

			("ROWS", Rows.as_str()),

			("ICONS", Icon_Rows.as_str()),

			("ASSETS", Asset_Rows.as_str()),

			("GALLERY", Gallery_Rows.as_str()),
		],
	)
}

/// Render the generated TypeScript theme table.
pub fn TypeScript(Output:&Output) -> String {

	let mut Rows = String::new();

	for Row in &Output.Themes {
		let _ = writeln!(Rows, "\t{{");

		let _ = writeln!(
			Rows,

			"\t\tExtensionID: {},",

			TypeScript_Str(&Row.ExtensionID)
		);

		let _ = writeln!(
			Rows,

			"\t\tPublisher: {},",

			TypeScript_Str(&Row.Publisher)
		);

		let _ = writeln!(Rows, "\t\tName: {},", TypeScript_Str(&Row.Name));

		let _ = writeln!(
			Rows,

			"\t\tDirectory: {},",

			TypeScript_Str(&Row.Directory)
		);

		let _ = writeln!(Rows, "\t\tKind: {},", TypeScript_Str(&Row.Kind));

		let _ = writeln!(Rows, "\t\tID: {},", TypeScript_Str(&Row.ID));

		let _ = writeln!(Rows, "\t\tLabel: {},", TypeScript_Str(&Row.Label));

		let _ =
			writeln!(Rows, "\t\tRawLabel: {},", TypeScript_Str(&Row.RawLabel));

		let _ = writeln!(Rows, "\t\tPath: {},", TypeScript_Str(&Row.Path));

		let _ =
			writeln!(Rows, "\t\tUITheme: {},", TypeScript_Str(&Row.UITheme));

		let _ = writeln!(Rows, "\t}},");
	}

	let Schema = TypeScript_Str(&Output.Schema);

	let Digest = TypeScript_Str(&Output.Digest);

	let Count = Output.Themes.len().to_string();

	let Header = Generator()
		.Code_Preamble(None, &[String::from(Asset_Tables_TypeScript_Source)]);

	crate::Render::Template::Fill(
		include_str!("Render/TypeScript.template"),

		&[
			("HEADER", Header.as_str()),

			("SCHEMA", Schema.as_str()),

			("DIGEST", Digest.as_str()),

			("COUNT", Count.as_str()),

			("ROWS", Rows.as_str()),
		],
	)
}

/// Computed structural invariants of the typed tables.
pub fn Invariants(Output:&Output) -> Vec<Hosted::Certificate::Invariant> {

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
		let mut Seen:Vec<&str> = Vec::new();

		for Row in &Output.Themes {
			if !Seen.contains(&Row.ExtensionID.as_str()) {
				Seen.push(Row.ExtensionID.as_str());
			}
		}

		Seen.len()
	};

	let Counts_Themes_Ok = Output.Counts.ThemeExtensions == Theme_Extensions;

	let mut Icon_Keys:std::collections::BTreeSet<&str> =
		std::collections::BTreeSet::new();

	let Icons_Ok = !Output.Icons.is_empty()

		&& Output.Icons.iter().all(|Row| {
			crate::Icon::Variant::Enum::From_Key(&Row.Key).is_some()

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

			Ok:Counts_Ok && Counts_Themes_Ok,

			Detail:format!(
				"mime={} themes={} themeExtensions={} cacheable={} assetRequest={}",

				Output.Counts.MIME,

				Output.Counts.Themes,

				Output.Counts.ThemeExtensions,

				Output.Counts.Cacheable,

				Output.Counts.AssetRequest
			),
		},

		Invariant {
			ID:String::from("Tables"),

			Ok:MIME_Ok && Themes_Ok,

			Detail:format!(
				"mime={} themes={} themeExtensions={} mimeValid={MIME_Ok} themesValid={Themes_Ok}",

				Output.MIME.len(),

				Output.Themes.len(),

				Theme_Extensions
			),
		},

		Invariant {
			ID:String::from("Graph"),

			Ok:Graph_Ok,

			Detail:format!(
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
	_Input:&super::Derive::Input,

	Output:&Output,

	Outputs:&[(&str, &str)],

	Certificate:&mut Hosted::Derivation::Certificate,
) {

	Hosted::Provenance::Emit::Attach(&Generator(), Certificate);

	Certificate.Inputs = Output
		.Inputs
		.iter()
		.map(|Each| {
			Hosted::Certificate::DigestRow {
				Path:Each.Path.clone(),
				Kind:Each.Kind.clone(),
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

	let mut Metadata = std::collections::BTreeMap::new();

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
			let Severity = match Each.Severity.as_str() {
				"Error" => Hosted::Derivation::Severity::Error,

				"Warning" => Hosted::Derivation::Severity::Warning,

				_ => Hosted::Derivation::Severity::Note,
			};

			Hosted::Derivation::Finding::New(
				Asset_Tables_Domain_ID,

				Severity,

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
	Input:&super::Derive::Input,

	Output:&Output,

	Outputs:&[(&str, &str)],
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
	Input:&super::Derive::Input,

	Output:&Output,

	Certificate:&mut Hosted::Derivation::Certificate,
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
	Input:&super::Derive::Input,

	Output:&Output,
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
