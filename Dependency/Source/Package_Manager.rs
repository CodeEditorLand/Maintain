//! # Dependency::Package_Manager: the pnpm and Tauri CLI package-manager pins
//!
//! ## Contract
//!
//! - `Struct`: the pnpm `Version` and `Integrity` (the part after `+` in
//!   `packageManager`), the `TauriCLI` version, the pnpm lockfile schema
//!   `LockfileVersion`, the pinned `Overrides` and the pinned
//!   `Package_Extensions`.
//! - `Override`: one `overrides` entry: `Name` and `Version`.
//! - `Package_Extension`: one `packageExtensions` dependency: `Name` (the
//!   package), `Dependency` and `Version`.
//! - `MUST` keep the package names verbatim; they are npm identifiers.
//!
//! ## Limits
//!
//! - Does not rewrite `package.json`, `pnpm-workspace.yaml` or
//!   `pnpm-lock.yaml`; the projections only read them.
//! - Does not model other pnpm settings; only the pinned entries are recorded.

/// One pinned `overrides` entry of `pnpm-workspace.yaml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Override {
	/// The npm package the override applies to.
	pub Name: &'static str,

	/// The version the override forces.
	pub Version: &'static str,
}

/// One pinned `packageExtensions` dependency of `pnpm-workspace.yaml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Package_Extension {
	/// The npm package whose published manifest is extended.
	pub Name: &'static str,

	/// The dependency edge the extension adds.
	pub Dependency: &'static str,

	/// The version the extension forces for that edge.
	pub Version: &'static str,
}

/// The package-manager pins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DependencyPackageManager {
	/// The pnpm version from `packageManager`.
	pub PnpmVersion: &'static str,

	/// The integrity half of `packageManager` (for example `sha512.<base64>`).
	pub PnpmIntegrity: &'static str,

	/// The `@tauri-apps/cli` version the root package pins.
	pub TauriCLI: &'static str,

	/// The pnpm lockfile schema version.
	pub LockfileVersion: &'static str,

	/// The pinned `overrides` entries.
	pub Overrides: &'static [Override],

	/// The pinned `packageExtensions` entries.
	pub Package_Extensions: &'static [Package_Extension],
}

/// The pinned `overrides` entries.
pub const OVERRIDES: &[Override] = &[
	Override {
		Name: "@azure/msal-node-extensions@5.3.2>keytar",

		Version: "file:Dependency/Microsoft/Dependency/Editor/extensions/microsoft-authentication/packageMocks/keytar",
	},
	Override {
		Name: "@codeeditorland/rest-darwin-arm64:optional",

		Version: "-",
	},
	Override { Name: "@codeeditorland/rest-darwin-x64:optional", Version: "-" },
	Override { Name: "@codeeditorland/rest-linux-x64:optional", Version: "-" },
	Override { Name: "@codeeditorland/rest-win32-x64:optional", Version: "-" },
	Override { Name: "@emmetio/stream-reader-utils", Version: "0.1.0" },
];

/// The pinned `packageExtensions` entries.
pub const PACKAGE_EXTENSIONS: &[Package_Extension] = &[Package_Extension {
	Name: "@vscode/extension-telemetry",

	Dependency: "@microsoft/applicationinsights-common",

	Version: "3.4.8",
}];

/// Validates one Override row: Name is required.
pub fn Validate_Override(Body: &Override) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("DependencyOverride: Name is required"));
	}

	Ok(())
}

/// Canonical DependencyOverride Container kind (`Body = Override`).
Carrier::Define_Container_Kind!(
	OverrideKind,
	"DependencyOverride",
	Override,
	Columns = ["Name", "Version"],
	Validate = Validate_Override
);
/// Canonical Container row for one Override.
pub type OverrideContainer = Carrier::Row<OverrideKind>;

impl Override {
	/// Wraps this Override row as one canonical Container row.
	pub fn As_Container(&self) -> OverrideContainer {
		OverrideContainer::From_Body(
			format!("DependencyOverride:{}", self.Name),
			self.clone(),
		)
	}
}

/// Validates one Package_Extension row: Name is required.
pub fn Validate_Package_Extension(
	Body: &Package_Extension,
) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"DependencyPackage_Extension: Name is required",
		));
	}

	Ok(())
}

/// Canonical DependencyPackage_Extension Container kind (`Body =
/// Package_Extension`).
Carrier::Define_Container_Kind!(
	Package_ExtensionKind,
	"DependencyPackage_Extension",
	Package_Extension,
	Columns = ["Name", "Dependency", "Version"],
	Validate = Validate_Package_Extension
);
/// Canonical Container row for one Package_Extension.
pub type Package_ExtensionContainer = Carrier::Row<Package_ExtensionKind>;

impl Package_Extension {
	/// Wraps this Package_Extension row as one canonical Container row.
	pub fn As_Container(&self) -> Package_ExtensionContainer {
		Package_ExtensionContainer::From_Body(
			format!("DependencyPackage_Extension:{}", self.Name),
			self.clone(),
		)
	}
}

/// Validates one DependencyPackageManager row: PnpmVersion is required.
pub fn Validate_DependencyPackageManager(
	Body: &DependencyPackageManager,
) -> Result<(), String> {
	if Body.PnpmVersion.trim().is_empty() {
		return Err(String::from(
			"DependencyDependencyPackageManager: PnpmVersion is required",
		));
	}

	Ok(())
}

/// Canonical DependencyDependencyPackageManager Container kind (`Body =
/// Struct`).
Carrier::Define_Container_Kind!(
	DependencyPackageManagerKind,
	"DependencyDependencyPackageManager",
	DependencyPackageManager,
	Columns = [
		"PnpmVersion",
		"PnpmIntegrity",
		"TauriCLI",
		"LockfileVersion",
		"Overrides",
		"Package_Extensions"
	],
	Validate = Validate_DependencyPackageManager
);
/// Canonical Container row for one DependencyPackageManager.
pub type DependencyPackageManagerContainer =
	Carrier::Row<DependencyPackageManagerKind>;

impl DependencyPackageManager {
	/// Wraps this DependencyPackageManager row as one canonical Container row.
	pub fn As_Container(&self) -> DependencyPackageManagerContainer {
		DependencyPackageManagerContainer::From_Body(
			format!("DependencyDependencyPackageManager:{}", self.PnpmVersion),
			self.clone(),
		)
	}
}
