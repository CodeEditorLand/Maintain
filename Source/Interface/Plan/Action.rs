//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Plan/Action.rs
//=============================================================================//
// Module: Action
//
// Brief Description: One thing an update run will do, in plan order.
//
// WHY THIS EXISTS:
// ================
//
// A plan is an ordered list of moves, and every move is one of two kinds:
// a program that resolves versions, or a version Land writes itself. Both
// live under one enum so the plan holds one list, which is what makes the
// order a fact: a tool that resolves versions always runs before the write
// that records what it resolved. A write also carries the entry it
// addresses - the file, the block and the name - so applying it re-reads
// the manifest and edits one token instead of trusting a copy captured
// while planning.
//
// WHAT IT REFUSES:
// ================
//
// - A shell: the program and its arguments stay a list, so no argument is
//   re-parsed and no quoting rule is invented here.
// - A write without an address: a version never travels alone.
// - A third kind: an update either runs a tool or writes a version.
//=============================================================================//

use std::path::PathBuf;

use crate::Interface::Manifest::Kind::Kind;

/// One command or write an update run performs, in plan order.
#[derive(Debug, Clone)]
pub enum Action {
	/// Run one external program that resolves versions.
	Command {
		/// Which ecosystem the command serves.
		Ecosystem:Kind,

		/// The line the plan prints for this command.
		Label:String,

		/// The program to run.
		Program:String,

		/// The arguments, in order, as the program receives them.
		Args:Vec<String>,

		/// The directory the program runs in.
		Cwd:PathBuf,
	},

	/// Write one version into one entry of one manifest.
	Write {
		/// Which ecosystem the write serves.
		Ecosystem:Kind,

		/// The line the plan prints for this write.
		Label:String,

		/// The manifest the write lands in.
		File:PathBuf,

		/// The block the entry sits in: a section or a group.
		Section:String,

		/// The dependency name the write addresses.
		Name:String,

		/// The version the entry holds now.
		From:String,

		/// The version the entry must hold afterwards.
		To:String,

		/// Whether the version is written with a leading `=`.
		Exact:bool,
	},
}
