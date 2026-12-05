
//! # Codegen::Identity: the typed identity a product document yields
//!
//! ## What this is
//!
//! The sixteen fields one product document yields - six required strings and
//! ten present only when the document names them - and the pass that renders
//! them and fans the document out.
//!
//! ## Why it exists
//!
//! The identity generator emits one TypeScript constant per field, and a
//! consumer imports the constant instead of hardcoding a string. Holding the
//! fields as a value means the generator decides once whether a field is
//! present, and the renderer never asks the product document twice for the
//! same answer. The complete configuration is carried beside the constants
//! because the generator also emits the whole document as one object.
//!
//! `Identity` is a noun, so the value keeps the family name and the producer
//! takes the verb: this file states the shape, `Identity::Generate` writes
//! the files.
//!
//! The emitted constant names are the existing TypeScript contract
//! (`ProductLicenseUrl`, not `ProductLicenseURL`), so this value keeps the
//! spelling a consumer already imports.
//!
//! ## What it refuses
//!
//! - A second parse: the generator resolves this value once and every
//!   constant reads it.
//! - An optional required field: the six fields every consumer needs are
//!   strings, and a document missing one is refused rather than emitted as
//!   `undefined`.
//! - A collision: the value and the producer never share one file.

pub mod Generate;

/// The typed identity constants a product document yields.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The short display name.
	pub NameShort:String,

	/// The long display name.
	pub NameLong:String,

	/// The filesystem-safe application name.
	pub ApplicationName:String,

	/// The user data folder name.
	pub DataFolderName:String,

	/// The semver version string.
	pub Version:String,

	/// The build commit hash.
	pub Commit:String,

	/// The release quality, when the document names one.
	pub Quality:Option<String>,

	/// The URL protocol scheme.
	pub URLProtocol:String,

	/// The server application name.
	pub ServerApplicationName:String,

	/// The embedder identifier, when the document names one.
	pub EmbedderIdentifier:Option<String>,

	/// The macOS bundle identifier, when the document names one.
	pub DarwinBundleIdentifier:Option<String>,

	/// The licence URL, when the document names one.
	pub LicenseURL:Option<String>,

	/// The issue-reporting URL, when the document names one.
	pub ReportIssueURL:Option<String>,

	/// The server data folder name, when the document names one.
	pub ServerDataFolderName:Option<String>,

	/// The extension gallery configuration, when the document names one.
	pub ExtensionsGallery:Option<serde_json::Value>,

	/// The complete product configuration object.
	pub Configuration:serde_json::Value,
}
