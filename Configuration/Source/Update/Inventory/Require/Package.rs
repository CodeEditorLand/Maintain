//! # Update::Inventory::Require::Package: one pinned package and its version
//!
//! ## Contract
//!
//! - `RequirePackage`: one pinned package: `Name`, `Kind`, `Version`, `Why`,
//!   `Probe` and per-platform `Installers`.
//! - `MUST` pin an exact `Version` string given to the installer, never a range
//!   (mechanism: `Version: String`).
//! - `MUST` keep `Probe` a program plus arguments, never a command line
//!   (mechanism: `Vec<String>`).
//! - `MUST` default `Installers` to empty when absent (mechanism:
//!   `#[serde(default)]`).
//!
//! ## Limits
//!
//! - Does not resolve or check the version; the installer is given the stated
//!   string.
//! - Does not interpret `Installers` or run `Probe`; the caller does.
//! - Nothing at this level: declaration file;
//!   `Update::Inventory::Require::Status` and the caller own probing and
//!   install reporting.

/// One pinned package, with the version the inventory names.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RequirePackage {
	/// The package name as its registry knows it.
	pub Name: String,

	/// Which installer owns this package.
	pub Kind: Kind::RequireKindEnum,

	/// The version the installer is given.
	pub Version: String,

	/// Why the availability layer cannot run without it.
	pub Why: String,

	/// The program and the arguments that prove it is present.
	pub Probe: Vec<String>,

	/// The install command per platform, keyed by the platform word.
	#[serde(default)]
	pub Installers: BBTreeMap<String, String>,
}

use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};

use super::Kind;
