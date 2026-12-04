//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Require/Package.rs
//=============================================================================//
// Module: Package
//
// Brief Description: One pinned package, with the version the inventory names.
//
// WHY THIS EXISTS:
// ================
//
// A binary reports its own version, so the inventory only has to prove it is
// there. A package is different: the version is the decision. `ncu` moves
// npm releases and `cargo-edit` provides `cargo upgrade`, and a machine with
// a different major of either behaves differently from the one a maintainer
// tested. Naming the version here means a bump is one edit in one file, and
// never a version carried in a script.
//
// WHAT IT REFUSES:
// ================
//
// - A range: the version is the version the installer is given.
// - A shell: the probe is a program and its arguments, never a command line.
// - A silent absence: an installer that is empty is printed as a manual step.
//=============================================================================//

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::Kind::Kind;

/// One pinned package, with the version the inventory names.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Package {
	/// The package name as its registry knows it.
	pub Name:String,

	/// Which installer owns this package.
	pub Kind:Kind,

	/// The version the installer is given.
	pub Version:String,

	/// Why the availability layer cannot run without it.
	pub Why:String,

	/// The program and the arguments that prove it is present.
	pub Probe:Vec<String>,

	/// The install command per platform, keyed by the platform word.
	#[serde(default)]
	pub Installers:BTreeMap<String, String>,
}
