//! # Dependency::Package_Manager: the pnpm and Tauri CLI package-manager pins
//!
//! ## Contract
//!
//! - `Struct`: the pnpm `Version` and `Integrity` (the part after `+` in
//!   `packageManager`), the `TauriCLI` version, the pnpm lockfile schema
//!   `LockfileVersion`, the pinned `Overrides` and the pinned
//!   `Package_Extensions`.
//! - `Override`: one `overrides` entry: `Name` and `Version`.
//! - `Package_Extension`: one `packageExtensions` dependency:
//!   `Name` (the package), `Dependency` and `Version`.
//! - `MUST` keep the package names verbatim; they are npm identifiers.
//!
//! ## Limits
//!
//! - Does not rewrite `package.json`, `pnpm-workspace.yaml` or
//!   `pnpm-lock.yaml`; the projections only read them.
//! - Does not model other pnpm settings; only the pinned entries are
//!   recorded.

/// One pinned `overrides` entry of `pnpm-workspace.yaml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Override {
	/// The npm package the override applies to.
	pub Name:&'static str,

	/// The version the override forces.
	pub Version:&'static str,
}

/// One pinned `packageExtensions` dependency of `pnpm-workspace.yaml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Package_Extension {
	/// The npm package whose published manifest is extended.
	pub Name:&'static str,

	/// The dependency edge the extension adds.
	pub Dependency:&'static str,

	/// The version the extension forces for that edge.
	pub Version:&'static str,
}

/// The package-manager pins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Struct {
	/// The pnpm version from `packageManager`.
	pub PnpmVersion:&'static str,

	/// The integrity half of `packageManager` (for example `sha512.<base64>`).
	pub PnpmIntegrity:&'static str,

	/// The `@tauri-apps/cli` version the root package pins.
	pub TauriCLI:&'static str,

	/// The pnpm lockfile schema version.
	pub LockfileVersion:&'static str,

	/// The pinned `overrides` entries.
	pub Overrides:&'static [Override],

	/// The pinned `packageExtensions` entries.
	pub Package_Extensions:&'static [Package_Extension],
}

/// The pinned `overrides` entries.
pub const OVERRIDES:&[Override] = &[
	Override {
		Name:"@azure/msal-node-extensions@5.3.2>keytar",

		Version:"file:Dependency/Microsoft/Dependency/Editor/extensions/microsoft-authentication/packageMocks/keytar",
	},

	Override {
		Name:"@codeeditorland/rest-darwin-arm64:optional",

		Version:"-",
	},

	Override {
		Name:"@codeeditorland/rest-darwin-x64:optional",

		Version:"-",
	},

	Override {
		Name:"@codeeditorland/rest-linux-x64:optional",

		Version:"-",
	},

	Override {
		Name:"@codeeditorland/rest-win32-x64:optional",

		Version:"-",
	},

	Override {
		Name:"@emmetio/stream-reader-utils",

		Version:"0.1.0",
	},
];

/// The pinned `packageExtensions` entries.
pub const PACKAGE_EXTENSIONS:&[Package_Extension] = &[Package_Extension {
	Name:"@vscode/extension-telemetry",

	Dependency:"@microsoft/applicationinsights-common",

	Version:"3.4.8",
}];
