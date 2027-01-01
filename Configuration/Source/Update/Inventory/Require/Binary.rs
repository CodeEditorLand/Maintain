//! # Update::Inventory::Require::Binary: one program the pass needs, and its proof
//!
//! ## Contract
//!
//! - `RequireBinary`: one program the update pass needs: `Name`, `Why`, `Probe`
//!   and per-platform `Installers`.
//! - `MUST` keep `Probe` a program plus arguments, never a command line
//!   (mechanism: `Vec<String>`).
//! - `MUST` default `Installers` to empty when absent (mechanism:
//!   `#[serde(default)]`).
//!
//! ## Limits
//!
//! - Does not pin a version; the program reports its own.
//! - Does not interpret `Installers` or run `Probe`; the caller does.
//! - Nothing at this level: declaration file;
//!   `Update::Inventory::Require::Status` and the caller own probing and
//!   install reporting.

/// One program the update pass needs, and how it is proven present.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RequireBinary {
	/// The name a maintainer knows the program by.
	pub Name: String,

	/// Why the update pass cannot run without it.
	pub Why: String,

	/// The program and the arguments that prove it is present.
	pub Probe: Vec<String>,

	/// The install command per platform, keyed by the platform word.
	#[serde(default)]
	pub Installers: BBTreeMap<String, String>,
}

use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};
