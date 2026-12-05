//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Release.rs
//=============================================================================//
// Module: Release
//
// Brief Description: One release: the version, its crates and its notes.
//
// WHY THIS EXISTS:
// ================
//
// A release is three answers a maintainer reads before anything is written:
// which version is being cut, which manifests will carry it, and what the
// history says about the change. Holding them in one value means the plan
// that is printed is the plan that is applied, so a dry run cannot describe
// a different release from the one the next command performs.
//
// WHAT IT REFUSES:
// ================
//
// - Behaviour: reading a manifest, walking a log and writing a version live
//   under `Function`, so nothing here touches the disk.
// - A guessed version: the value carries the version a caller named, never
//   one this crate derived from a tag or a date.
// - A count: the crates and the notes are the lists, and the renderer
//   counts them.
//
// Exports: `ReleasePlan`, the entry shape; its relations are the children.
//=============================================================================//

/// One workspace member a release would rewrite.
pub mod Member;

/// One release: the version, the crates that carry it, the notes.
#[derive(Debug, Clone)]
pub struct ReleasePlan {
	/// The version every manifest will hold.
	pub Version:String,

	/// Every member that declares its own version, with the one it holds.
	pub Crates:Vec<Member::Member>,

	/// The changelog entries the history holds, newest first.
	pub Notes:Vec<String>,
}
