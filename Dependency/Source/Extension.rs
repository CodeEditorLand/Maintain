//! # Dependency::Extension: the pinned upstream product extension entries
//!
//! ## Contract
//!
//! - `Struct`: one `builtInExtensions` pin: `Name`, `Version` and lowercase
//!   `SHA256` of the VSIX archive.
//! - `ROWS`: the pinned entries in upstream `product.json` order.
//! - `MUST` keep the names verbatim (`ms-vscode.js-debug`, ...); they are
//!   upstream extension identifiers.
//!
//! ## Limits
//!
//! - Does not download, resolve or verify a VSIX; it records the pin only.
//! - Does not read `product.json`; `Project::Product_Table` reads it.

/// One pinned upstream `builtInExtensions` entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DependencyExtension {
	/// The upstream extension identifier, for example `ms-vscode.js-debug`.
	pub Name: &'static str,

	/// The exact published version the product pins.
	pub Version: &'static str,

	/// Lowercase hexadecimal SHA-256 of the VSIX archive.
	pub SHA256: &'static str,
}

/// The pinned upstream product extensions.
pub const ROWS: &[DependencyExtension] = &[
	DependencyExtension {
		Name: "ms-vscode.js-debug-companion",

		Version: "1.1.3",

		SHA256: "7380a890787452f14b2db7835dfa94de538caf358ebc263f9d46dd68ac52de93",
	},
	DependencyExtension {
		Name: "ms-vscode.js-debug",

		Version: "1.151.0",

		SHA256: "d2192e1dc0475330b306f637e286189981f54ab498655e746a4d81aa3758a4a1",
	},
	DependencyExtension {
		Name: "ms-vscode.vscode-js-profile-table",

		Version: "1.0.11",

		SHA256: "a962a1e6a3baf74c9354b7f47fa96e6d6f0423a63bff55d7f976b6134a748ae9",
	},
];

/// Validates one DependencyExtension row: Name is required.
pub fn Validate_DependencyExtension(
	Body: &DependencyExtension,
) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"DependencyDependencyExtension: Name is required",
		));
	}

	Ok(())
}

/// Canonical DependencyDependencyExtension Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	DependencyExtensionKind,
	"DependencyDependencyExtension",
	DependencyExtension,
	Columns = ["Name", "Version", "SHA256"],
	Validate = Validate_DependencyExtension
);
/// Canonical Container row for one DependencyExtension.
pub type DependencyExtensionContainer = Carrier::Row<DependencyExtensionKind>;

impl DependencyExtension {
	/// Wraps this DependencyExtension row as one canonical Container row.
	pub fn As_Container(&self) -> DependencyExtensionContainer {
		DependencyExtensionContainer::From_Body(
			format!("DependencyDependencyExtension:{}", self.Name),
			self.clone(),
		)
	}
}
