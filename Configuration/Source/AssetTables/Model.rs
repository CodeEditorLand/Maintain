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
pub const Output_Schema:&str = "Land.AssetTables/1";

/// One fingerprinted input file with its SHA-256 digest.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct InputDigest {

	pub Path:String,

	/// `File` for a digested file. Absent optional label tables are recorded
	/// by path in `Output.Absent_Optional_Inputs`, never as a `Missing` row.
	pub Kind:String,

	pub SHA256:String,

	pub Bytes:u64,
}

/// One extension-to-media-type row projected from the single
/// `Hosted::MIME::FromExtension::ROWS` table.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MIMERow {

	/// Lowercase extension without the leading dot.
	pub Extension:String,

	/// The full media type including any `; charset=utf-8` parameter.
	pub MediaType:String,

	/// The parameter-free media type served as `Content-Type`.
	pub Bare:String,

	/// Whether the `land://` static-asset cache may retain a response for this
	/// extension.
	pub Cacheable:bool,

	/// Whether an upstream HTML non-2xx answer for this extension is rewritten
	/// to an empty `text/plain` asset miss.
	pub AssetRequest:bool,
}

/// One built-in theme contribution with its resolved label.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ThemeRow {

	/// Extension id (`<publisher>.<name>`) the contribution belongs to.
	pub ExtensionID:String,

	pub Publisher:String,

	pub Name:String,

	/// Built-in extension directory name under the pinned extensions root.
	pub Directory:String,

	/// `theme`, `iconTheme` or `productIconTheme`.
	pub Kind:String,

	/// Theme id as contributed by the manifest.
	pub ID:String,

	/// Label with `%key%` resolved through `package.nls.json`.
	pub Label:String,

	/// The manifest label before localization.
	pub RawLabel:String,

	/// Theme file path relative to the extension directory.
	pub Path:String,

	/// Color theme base (`vs`, `vs-dark`, `hc-black`, `hc-light`) or empty.
	pub UITheme:String,
}

/// One icon variant row projected from `Icon::Variant::Enum::All`.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct IconRow {

	/// Stable variant key (`default`, `rustonly`, `nodefirst`, `full`,
	/// `bundled`, `embedded` or `reactor`).
	pub Key:String,

	/// Display label used in reports.
	pub Label:String,

	/// Land-root-relative SVG art source (`Element/Mountain/app-icon*.svg`).
	pub Source:String,

	/// Accent written into the SVG's `data-icon-role="accent"` slots.
	pub Accent:String,

	/// Fill of the icon's second (mark) rectangle.
	pub MarkFill:String,

	/// Fill-opacity of the icon's second (mark) rectangle.
	pub MarkOpacity:String,

	/// Compiled-tree-relative generic product-logo asset.
	pub CodeIcon:String,

	/// Compiled-tree-relative dark-theme titlebar asset.
	pub TitlebarDark:String,

	/// Compiled-tree-relative light-theme titlebar asset.
	pub TitlebarLight:String,
}

/// One declared asset file with its consumer edges.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AssetRow {

	/// Land-root-relative path of the declared asset.
	pub Path:String,

	/// `icon-source`, `theme-file`, `codicon-definition` or `gallery-product`.
	pub Kind:String,

	/// File byte length (`0` when the declared asset is missing).
	pub Bytes:u64,

	/// Lowercase SHA-256 hex of the file (`""` when missing).
	pub SHA256:String,

	/// Whether the declared file exists on disk.
	pub Present:bool,

	/// Consumer identifiers that read or emit this asset.
	pub Consumers:Vec<String>,
}

/// One gallery configuration row from the authored product document.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct GalleryRow {

	pub Key:String,

	pub Value:String,

	pub Consumer:String,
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
	pub MIME:usize,

	pub Themes:usize,

	pub ThemeExtensions:usize,

	pub Cacheable:usize,

	pub AssetRequest:usize,

	pub Icons:usize,

	pub Assets:usize,

	pub Gallery:usize,
}

/// One non-fatal derivation finding.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Finding {
	pub Severity:String,

	pub Code:String,

	pub Message:String,

	pub Subject:Option<String>,
}

/// Typed output of the `Maintain.AssetTables` derivation.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Output {
	pub Schema:String,

	pub Digest:String,

	pub MIME:Vec<MIMERow>,

	pub Themes:Vec<ThemeRow>,

	pub Icons:Vec<IconRow>,

	pub Assets:Vec<AssetRow>,

	pub Gallery:Vec<GalleryRow>,

	pub Counts:Counts,

	pub Findings:Vec<Finding>,

	/// Sorted relative paths of optional label tables that were absent when
	/// the tables were derived. Attested in the certificate metadata while
	/// the fingerprint still distinguishes absence from any file content.
	pub Absent_Optional_Inputs:Vec<String>,

	pub Inputs:Vec<InputDigest>,
}
