//! # Update::Planning::Plan::Model::Action: one thing an update run will do
//!
//! ## Contract
//!
//! - `ModelActionEnum`: one command that resolves versions or one write of a
//!   version into a manifest entry, in plan order.
//! - `MUST` keep a command's program and arguments as a list, never a shell
//!   string (mechanism: `Program: String` and `Args: Vec<String>`).
//! - `MUST` carry the full address of a write (`File`, `Section`, `Name`,
//!   `From`, `To`, `Exact`) so applying re-reads and edits one token
//!   (mechanism: `Write` variant fields).
//!
//! ## Limits
//!
//! - Does not execute or write anything; `Apply` performs the action.
//! - Closed to two kinds: an update either runs a tool or writes a version.

/// One command or write an update run performs, in plan order.
#[derive(Debug, Clone)]
pub enum ModelActionEnum {
	/// Run one external program that resolves versions.
	Command {
		/// Which ecosystem the command serves.
		Ecosystem: Kind::ManifestKindEnum,

		/// The line the plan prints for this command.
		Label: String,

		/// The program to run.
		Program: String,

		/// The arguments, in order, as the program receives them.
		Args: Vec<String>,

		/// The directory the program runs in.
		CWD: PathBuf,
	},

	/// Write one version into one entry of one manifest.
	Write {
		/// Which ecosystem the write serves.
		Ecosystem: Kind::ManifestKindEnum,

		/// The line the plan prints for this write.
		Label: String,

		/// The manifest the write lands in.
		File: PathBuf,

		/// The block the entry sits in: a section or a group.
		Section: String,

		/// The dependency name the write addresses.
		Name: String,

		/// The version the entry holds now.
		From: String,

		/// The version the entry must hold afterwards.
		To: String,

		/// Whether the version is written with a leading `=`.
		Exact: bool,
	},
}

use std::path::PathBuf;

use ::Manifest::Kind;
