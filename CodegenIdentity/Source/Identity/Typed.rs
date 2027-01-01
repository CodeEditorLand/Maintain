//! # CodegenIdentity::Identity::Typed: the typed identity a product document yields
//!
//! ## Contract
//!
//! - `IdentityTyped`: the typed identity constants a product document yields:
//!   the required and optional product fields and the complete product
//!   configuration object.

/// The typed identity constants a product document yields.
#[derive(Debug, Clone)]
pub struct IdentityTyped {
	/// The short display name.
	pub NameShort: String,

	/// The long display name.
	pub NameLong: String,

	/// The filesystem-safe application name.
	pub ApplicationName: String,

	/// The user data folder name.
	pub DataFolderName: String,

	/// The semver version string.
	pub Version: String,

	/// The build commit hash.
	pub Commit: String,

	/// The release quality, when the document names one.
	pub Quality: Option<String>,

	/// The URL protocol scheme.
	pub URLProtocol: String,

	/// The server application name.
	pub ServerApplicationName: String,

	/// The embedder identifier, when the document names one.
	pub EmbedderIdentifier: Option<String>,

	/// The macOS bundle identifier, when the document names one.
	pub DarwinBundleIdentifier: Option<String>,

	/// The licence URL, when the document names one.
	pub LicenseURL: Option<String>,

	/// The issue-reporting URL, when the document names one.
	pub ReportIssueURL: Option<String>,

	/// The server data folder name, when the document names one.
	pub ServerDataFolderName: Option<String>,

	/// The extension gallery configuration, when the document names one.
	pub ExtensionsGallery: Option<serde_json::Value>,

	/// The complete product configuration object.
	pub Configuration: serde_json::Value,
}

/// Validates one IdentityTyped row: NameShort is required.
pub fn Validate_IdentityTyped(Body: &IdentityTyped) -> Result<(), String> {
	if Body.NameShort.trim().is_empty() {
		return Err(String::from(
			"CodegenIdentityIdentityTyped: NameShort is required",
		));
	}

	Ok(())
}

// Canonical CodegenIdentityIdentityTyped Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	IdentityTypedKind,
	"CodegenIdentityIdentityTyped",
	IdentityTyped,
	Columns = [
		"NameShort",
		"NameLong",
		"ApplicationName",
		"DataFolderName",
		"Version",
		"Commit",
		"Quality",
		"URLProtocol",
		"ServerApplicationName",
		"EmbedderIdentifier",
		"DarwinBundleIdentifier",
		"LicenseURL",
		"ReportIssueURL",
		"ServerDataFolderName",
		"ExtensionsGallery",
		"Configuration"
	],
	Validate = Validate_IdentityTyped
);

/// Canonical Container row for one IdentityTyped.
pub type IdentityTypedContainer = Carrier::Row<IdentityTypedKind>;

impl IdentityTyped {
	/// Wraps this IdentityTyped row as one canonical Container row.
	pub fn As_Container(&self) -> IdentityTypedContainer {
		IdentityTypedContainer::From_Body(
			format!("CodegenIdentityIdentityTyped:{}", self.NameShort),
			self.clone(),
		)
	}
}
