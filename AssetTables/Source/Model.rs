//! # AssetTables::Model: typed static MIME and theme tables
//!
//! ## Contract
//!
//! - `Output` is the typed in-memory result of the derivation: MIME rows in
//!   `Hosted::MIME` order, built-in theme contribution rows in extension-id and
//!   manifest order, row counts, non-fatal findings and the input digests
//!   recorded by the certificate.
//! - Every row type round-trips through serde for the derivation machine's
//!   optional persistent cache.
//!
//! ## Limits
//!
//! - Data only: lookup and matching semantics live in Mountain's scheme
//!   handlers and Sky's theme bridge, not in this model.

/// Schema tag of the generated Rust and TypeScript projections.
pub const Output_Schema: &str = "Land.AssetTables/1";

/// One fingerprinted input file with its SHA-256 digest.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct InputDigest {

	pub Path: String,

	/// `File` for a digested file. Absent optional label tables are recorded
	/// by path in `Output.Absent_Optional_Inputs`, never as a `Missing` row.
	pub Kind: String,

	pub SHA256: String,

	pub Bytes: u64,
}

/// One extension-to-media-type row projected from the single
/// `Hosted::MIME::FromExtension::ROWS` table.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MIMERow {

	/// Lowercase extension without the leading dot.
	pub Extension: String,

	/// The full media type including any `; charset=utf-8` parameter.
	pub MediaType: String,

	/// The parameter-free media type served as `Content-Type`.
	pub Bare: String,

	/// Whether the `land://` static-asset cache may retain a response for this
	/// extension.
	pub Cacheable: bool,

	/// Whether an upstream HTML non-2xx answer for this extension is rewritten
	/// to an empty `text/plain` asset miss.
	pub AssetRequest: bool,
}

/// One built-in theme contribution with its resolved label.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ThemeRow {

	/// Extension id (`<publisher>.<name>`) the contribution belongs to.
	pub ExtensionID: String,

	pub Publisher: String,

	pub Name: String,

	/// Built-in extension directory name under the pinned extensions root.
	pub Directory: String,

	/// `theme`, `iconTheme` or `productIconTheme`.
	pub Kind: String,

	/// Theme id as contributed by the manifest.
	pub ID: String,

	/// Label with `%key%` resolved through `package.nls.json`.
	pub Label: String,

	/// The manifest label before localization.
	pub RawLabel: String,

	/// Theme file path relative to the extension directory.
	pub Path: String,

	/// Color theme base (`vs`, `vs-dark`, `hc-black`, `hc-light`) or empty.
	pub UITheme: String,
}

/// One icon variant row projected from `Icon::Variant::IconVariant::All`.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct IconRow {

	/// Stable variant key (`default`, `rustonly`, `nodefirst`, `full`,
	/// `bundled`, `embedded` or `reactor`).
	pub Key: String,

	/// Display label used in reports.
	pub Label: String,

	/// Land-root-relative SVG art source (`Element/Mountain/app-icon*.svg`).
	pub Source: String,

	/// Accent written into the SVG's `data-icon-role="accent"` slots.
	pub Accent: String,

	/// Fill of the icon's second (mark) rectangle.
	pub MarkFill: String,

	/// Fill-opacity of the icon's second (mark) rectangle.
	pub MarkOpacity: String,

	/// Compiled-tree-relative generic product-logo asset.
	pub CodeIcon: String,

	/// Compiled-tree-relative dark-theme titlebar asset.
	pub TitlebarDark: String,

	/// Compiled-tree-relative light-theme titlebar asset.
	pub TitlebarLight: String,
}

/// One declared asset file with its consumer edges.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AssetRow {

	/// Land-root-relative path of the declared asset.
	pub Path: String,

	/// `icon-source`, `theme-file`, `codicon-definition` or `gallery-product`.
	pub Kind: String,

	/// File byte length (`0` when the declared asset is missing).
	pub Bytes: u64,

	/// Lowercase SHA-256 hex of the file (`""` when missing).
	pub SHA256: String,

	/// Whether the declared file exists on disk.
	pub Present: bool,

	/// Consumer identifiers that read or emit this asset.
	pub Consumers: Vec<String>,
}

/// One gallery configuration row from the authored product document.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct GalleryRow {

	pub Key: String,

	pub Value: String,

	pub Consumer: String,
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
	pub MIME: usize,

	pub Themes: usize,

	pub ThemeExtensions: usize,

	pub Cacheable: usize,

	pub AssetRequest: usize,

	pub Icons: usize,

	pub Assets: usize,

	pub Gallery: usize,
}

/// One non-fatal derivation finding.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Finding {
	pub Severity: String,

	pub Code: String,

	pub Message: String,

	pub Subject: Option<String>,
}

/// Typed output of the `Maintain.AssetTables` derivation.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Output {
	pub Schema: String,

	pub Digest: String,

	pub MIME: Vec<MIMERow>,

	pub Themes: Vec<ThemeRow>,

	pub Icons: Vec<IconRow>,

	pub Assets: Vec<AssetRow>,

	pub Gallery: Vec<GalleryRow>,

	pub Counts: Counts,

	pub Findings: Vec<Finding>,

	/// Sorted relative paths of optional label tables that were absent when
	/// the tables were derived. Attested in the certificate metadata while
	/// the fingerprint still distinguishes absence from any file content.
	pub Absent_Optional_Inputs: Vec<String>,

	pub Inputs: Vec<InputDigest>,
}

/// Validates one fingerprinted input row: Path, Kind and SHA256 are required.
pub fn Validate_Input_Digest(Body: &InputDigest) -> Result<(), String> {
	if Body.Path.trim().is_empty()
		|| Body.Kind.trim().is_empty()
		|| Body.SHA256.trim().is_empty()
	{
		return Err(format!(
			"asset-tables input `{}`: Path, Kind and SHA256 are required",
			Body.Path
		));
	}

	Ok(())
}

/// Validates one MIME row: Extension, MediaType and parameter-free Bare are
/// required.
pub fn Validate_MIME_Row(Body: &MIMERow) -> Result<(), String> {
	if Body.Extension.trim().is_empty()
		|| Body.MediaType.trim().is_empty()
		|| Body.Bare.trim().is_empty()
	{
		return Err(format!(
			"asset-tables MIME `{}`: Extension, MediaType and Bare are required",
			Body.Extension
		));
	}

	if Body.Bare.contains(';') {
		return Err(format!(
			"asset-tables MIME `{}`: Bare must be the parameter-free media type",
			Body.Extension
		));
	}

	Ok(())
}

/// Validates one theme row: owning extension, closed Kind, id, label and path
/// are required.
pub fn Validate_Theme_Row(Body: &ThemeRow) -> Result<(), String> {
	if Body.ExtensionID.trim().is_empty()
		|| Body.ID.trim().is_empty()
		|| Body.Label.trim().is_empty()
		|| Body.Path.trim().is_empty()
	{
		return Err(format!(
			"asset-tables theme `{}`: ExtensionID, ID, Label and Path are required",
			Body.ID
		));
	}

	if !matches!(Body.Kind.as_str(), "theme" | "iconTheme" | "productIconTheme")
	{
		return Err(format!(
			"asset-tables theme `{}`: Kind `{}` is not theme, iconTheme or productIconTheme",
			Body.ID, Body.Kind
		));
	}

	Ok(())
}

/// Validates one icon row: every variant slot is required.
pub fn Validate_Icon_Row(Body: &IconRow) -> Result<(), String> {
	if Body.Key.trim().is_empty()
		|| Body.Label.trim().is_empty()
		|| Body.Source.trim().is_empty()
		|| Body.CodeIcon.trim().is_empty()
	{
		return Err(format!(
			"asset-tables icon `{}`: Key, Label, Source and CodeIcon are required",
			Body.Key
		));
	}

	Ok(())
}

/// Validates one declared asset row: Path and Kind are required.
pub fn Validate_Asset_Row(Body: &AssetRow) -> Result<(), String> {
	if Body.Path.trim().is_empty() || Body.Kind.trim().is_empty() {
		return Err(format!(
			"asset-tables asset `{}`: Path and Kind are required",
			Body.Path
		));
	}

	Ok(())
}

/// Validates one gallery row: Key, Value and Consumer are required.
pub fn Validate_Gallery_Row(Body: &GalleryRow) -> Result<(), String> {
	if Body.Key.trim().is_empty()
		|| Body.Value.trim().is_empty()
		|| Body.Consumer.trim().is_empty()
	{
		return Err(format!(
			"asset-tables gallery `{}`: Key, Value and Consumer are required",
			Body.Key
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
			"asset-tables finding `{}`: Severity, Code and Message are required",
			Body.Code
		));
	}

	Ok(())
}

/// Validates the typed derivation output: schema tag, digest and table counts.
pub fn Validate_Output(Body: &Output) -> Result<(), String> {
	if Body.Schema != Output_Schema {
		return Err(format!(
			"asset-tables output schema `{}`, expected `{Output_Schema}`",
			Body.Schema
		));
	}

	if Body.Digest.trim().is_empty() {
		return Err(String::from("asset-tables output: Digest is required"));
	}

	let Counts = &Body.Counts;

	if Counts.MIME != Body.MIME.len()
		|| Counts.Themes != Body.Themes.len()
		|| Counts.Icons != Body.Icons.len()
		|| Counts.Assets != Body.Assets.len()
		|| Counts.Gallery != Body.Gallery.len()
	{
		return Err(String::from(
			"asset-tables output: Counts must equal the table lengths",
		));
	}

	for Window in Body.Absent_Optional_Inputs.windows(2) {
		if Window[0] >= Window[1] {
			return Err(format!(
				"asset-tables output: Absent_Optional_Inputs must be sorted and unique at `{}`",
				Window[1]
			));
		}
	}

	Ok(())
}

// Canonical Container kind for one fingerprinted input row (`Body =
// InputDigest`).
Common::Define_Notice_Kind!(
	InputDigestKind,
	"AssetTablesInput",
	InputDigest,
	Columns = ["Path", "Kind", "SHA256", "Bytes"],
	Validate = Validate_Input_Digest
);
/// Canonical Container row for one fingerprinted input.
pub type InputDigestContainer = Common::Notice::Row<InputDigestKind>;

// Canonical Container kind for one MIME row (`Body = MIMERow`).
Common::Define_Notice_Kind!(
	MIMERowKind,
	"AssetTablesMIME",
	MIMERow,
	Columns = ["Extension", "MediaType", "Bare", "Cacheable", "AssetRequest"],
	Validate = Validate_MIME_Row
);
/// Canonical Container row for one MIME row.
pub type MIMERowContainer = Common::Notice::Row<MIMERowKind>;

// Canonical Container kind for one theme row (`Body = ThemeRow`).
Common::Define_Notice_Kind!(
	ThemeRowKind,
	"AssetTablesTheme",
	ThemeRow,
	Columns = [
		"ExtensionID",
		"Publisher",
		"Name",
		"Directory",
		"Kind",
		"ID",
		"Label",
		"RawLabel",
		"Path",
		"UITheme"
	],

	Validate = Validate_Theme_Row
);

/// Canonical Container row for one theme row.
pub type ThemeRowContainer = Common::Notice::Row<ThemeRowKind>;

// Canonical Container kind for one icon row (`Body = IconRow`).
Common::Define_Notice_Kind!(
	IconRowKind,

	"AssetTablesIcon",

	IconRow,

	Columns = [
		"Key",

		"Label",

		"Source",

		"Accent",

		"MarkFill",

		"MarkOpacity",

		"CodeIcon",

		"TitlebarDark",

		"TitlebarLight"
	],

	Validate = Validate_Icon_Row
);

/// Canonical Container row for one icon row.
pub type IconRowContainer = Common::Notice::Row<IconRowKind>;

// Canonical Container kind for one declared asset row (`Body = AssetRow`).
Common::Define_Notice_Kind!(
	AssetRowKind,

	"AssetTablesAsset",

	AssetRow,

	Columns = ["Path", "Kind", "Bytes", "SHA256", "Present", "Consumers"],

	Validate = Validate_Asset_Row
);

/// Canonical Container row for one declared asset.
pub type AssetRowContainer = Common::Notice::Row<AssetRowKind>;

// Canonical Container kind for one gallery row (`Body = GalleryRow`).
Common::Define_Notice_Kind!(
	GalleryRowKind,

	"AssetTablesGallery",

	GalleryRow,

	Columns = ["Key", "Value", "Consumer"],

	Validate = Validate_Gallery_Row
);

/// Canonical Container row for one gallery row.
pub type GalleryRowContainer = Common::Notice::Row<GalleryRowKind>;

// Canonical Container kind for the row counts (`Body = Counts`).
Common::Define_Notice_Kind!(
	CountsKind,

	"AssetTablesCounts",

	Counts,

	Columns = [
		"MIME",

		"Themes",

		"ThemeExtensions",

		"Cacheable",

		"AssetRequest",

		"Icons",

		"Assets",

		"Gallery"
	]
);

/// Canonical Container row for the row counts.
pub type CountsContainer = Common::Notice::Row<CountsKind>;

// Canonical Container kind for one non-fatal finding (`Body = Finding`).
Common::Define_Notice_Kind!(
	FindingKind,

	"AssetTablesFinding",

	Finding,

	Columns = ["Severity", "Code", "Message", "Subject"],

	Validate = Validate_Finding
);

/// Canonical Container row for one non-fatal finding.
pub type FindingContainer = Common::Notice::Row<FindingKind>;

// Canonical Container kind for the typed derivation output (`Body = Output`).
Common::Define_Notice_Kind!(
	OutputKind,

	"AssetTablesOutput",

	Output,

	Columns = [
		"Schema",

		"Digest",

		"MIME",

		"Themes",

		"Icons",

		"Assets",

		"Gallery",

		"Counts",

		"Findings",

		"Absent_Optional_Inputs",

		"Inputs"
	],

	Validate = Validate_Output
);

/// Canonical Container row for the typed derivation output.
pub type OutputContainer = Common::Notice::Row<OutputKind>;

impl Counts {

	/// Total rows across every table, measured in Containers (1 row = 1 C).
	pub fn Total(&self) -> Common::Notice::ContainerCount {
		Common::Notice::ContainerCount::New(
			(self.MIME + self.Themes + self.Icons + self.Assets + self.Gallery)
				as u64,
		)
	}

	/// Wraps these counts as one canonical Container row.
	pub fn As_Container(&self) -> CountsContainer {
		CountsContainer::From_Body(String::from("AssetTables:Counts"), *self)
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

impl MIMERow {

	/// Wraps this MIME row as one canonical Container row.
	pub fn As_Container(&self) -> MIMERowContainer {
		MIMERowContainer::From_Body(
			format!("MIME:{}", self.Extension),

			self.clone(),
		)
	}
}

impl ThemeRow {

	/// Wraps this theme row as one canonical Container row.
	pub fn As_Container(&self) -> ThemeRowContainer {
		ThemeRowContainer::From_Body(
			format!("Theme:{}:{}", self.ExtensionID, self.ID),

			self.clone(),
		)
	}
}

impl IconRow {

	/// Wraps this icon row as one canonical Container row.
	pub fn As_Container(&self) -> IconRowContainer {
		IconRowContainer::From_Body(format!("Icon:{}", self.Key), self.clone())
	}
}

impl AssetRow {

	/// Wraps this declared asset as one canonical Container row.
	pub fn As_Container(&self) -> AssetRowContainer {
		AssetRowContainer::From_Body(
			format!("Asset:{}", self.Path),

			self.clone(),
		)
	}
}

impl GalleryRow {

	/// Wraps this gallery row as one canonical Container row.
	pub fn As_Container(&self) -> GalleryRowContainer {
		GalleryRowContainer::From_Body(
			format!("Gallery:{}", self.Key),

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
			String::from("AssetTables:Output"),

			self.clone(),
		)
	}
}
