//! # Update::Require: the tooling the update pass cannot work without
//!
//! ## What this is
//!
//! The inventory once it is read: every program the pass needs, and every
//! pinned package the availability layer needs. Its relations are the
//! child modules.
//!
//! ## Why it exists
//!
//! A maintainer's machine is part of the build: `ncu` resolves the npm
//! half, `cargo upgrade` the Rust half, and a fresh clone that lacks either
//! fails in a way nobody can reproduce. The list of tools, the version each
//! one is pinned to and the command that installs it are data - they live
//! in two files under `Require/` - and this type is that data once it is
//! read.
//!
//! Holding the inventory here means a version bump is one edit in one file,
//! and the verb that reports it cannot carry a second copy of the list.
//!
//! ## What it refuses
//!
//! - A command line: an entry names a program, its probe and its installer, and
//!   the seam that runs one lives under `Runtime`.
//! - A guessed version: a pinned package states its version in the file.
//! - Behaviour: no probe, no install and no file read lives here.
//!
//! Exports: `Struct`, the entry shape; its relations are the child
//! modules.

use serde::{Deserialize, Serialize};

pub mod Binary;

pub mod Kind;

pub mod Package;

pub mod Status;

/// The whole tooling inventory of Land.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// Every program the update pass needs before it starts.
	#[serde(default)]
	pub Binaries:Vec<Binary::Struct>,

	/// Every package the availability layer needs, at its pinned version.
	#[serde(default)]
	pub Packages:Vec<Package::Struct>,
}
