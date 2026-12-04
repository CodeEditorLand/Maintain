//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Require/Binary.rs
//=============================================================================//
// Module: Binary
//
// Brief Description: One program the update pass needs, and how it is proven.
//
// WHY THIS EXISTS:
// ================
//
// A binary entry answers three questions at once, and every one of them is
// data: what the program is called, why the pass cannot run without it, and
// which command proves it is there. `probe` is both the presence check and
// the version report, so a maintainer who asks why a machine fails gets the
// same command the pass ran.
//
// The installer is keyed by platform because the way a program is installed
// is the one thing that genuinely differs between macOS, Linux and Windows;
// an empty command means "install this by hand" and the entry says so.
//
// WHAT IT REFUSES:
// ================
//
// - A version: a program reports its own, so the entry never pins one.
// - A shell: the probe is a program and its arguments, never a command line.
// - A silent absence: an installer that is empty is printed as a manual step.
//=============================================================================//

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// One program the update pass needs, and how it is proven present.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Binary {
	/// The name a maintainer knows the program by.
	pub Name:String,

	/// Why the update pass cannot run without it.
	pub Why:String,

	/// The program and the arguments that prove it is present.
	pub Probe:Vec<String>,

	/// The install command per platform, keyed by the platform word.
	#[serde(default)]
	pub Installers:BTreeMap<String, String>,
}
