//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Require.rs
//=============================================================================//
// Module: Require
//
// Brief Description: The tooling the update pass cannot work without.
//
// WHY THIS EXISTS:
// ================
//
// A maintainer's machine is part of the build: `ncu` resolves the npm half,
// `cargo upgrade` the Rust half, and a fresh clone that lacks either fails
// in a way nobody can reproduce. The list of tools, the version each one is
// pinned to and the command that installs it are data - they live in two
// files under `Require/` - and this type is that data once it is read.
//
// Holding the inventory here means a version bump is one edit in one file,
// and the verb that reports it cannot carry a second copy of the list.
//
// WHAT IT REFUSES:
// ================
//
// - A command line: an entry names a program, its probe and its installer,
//   and the seam that runs one lives under `Function`.
// - A guessed version: a pinned package states its version in the file.
// - Behaviour: no probe, no install and no file read lives here.
//
// Exports: `Require`, the entry shape; its relations are the child modules.
//=============================================================================//

use serde::{Deserialize, Serialize};

/// One program the update pass needs, and how it is proven present.
pub mod Binary;

/// How one package is installed.
pub mod Kind;

/// One pinned package, with the version the inventory names.
pub mod Package;

/// What one entry reports when it is probed.
pub mod Status;

/// The whole tooling inventory of Land.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Require {
	/// Every program the update pass needs before it starts.
	#[serde(default)]
	pub Binaries:Vec<Binary::Binary>,

	/// Every package the availability layer needs, at its pinned version.
	#[serde(default)]
	pub Packages:Vec<Package::Package>,
}
