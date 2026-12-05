//! # Release: one release and the three steps that produce it
//!
//! ## What this is
//!
//! A release is three answers a maintainer reads before anything is
//! written: which version is being cut, which manifests will carry it, and
//! what the history says about the change. Holding them in one value means
//! the plan that is printed is the plan that is applied, so a dry run
//! cannot describe a different release from the one the next command
//! performs.
//!
//! ## Why it exists
//!
//! A release is three steps in a fixed order: read every manifest that
//! states a version, read the history the changelog comes from, and write
//! the new version only when the caller asked for a write. Keeping the
//! three beside each other means the plan a dry run prints is built by the
//! same two readers the applied run uses, so the two can never describe
//! different releases.
//!
//! ## What it refuses
//!
//! - A write without a decision: every module here takes the flag and the verb
//!   refuses the write when the flag is absent.
//! - A second spawn site: no module below starts a program; the version is
//!   computed and written in process.
//! - A guessed version: the version arrives from the caller.
//! - Behaviour: reading a manifest, walking a log and writing a version live
//!   under the child modules, so the value here touches no disk.
//!
//! Exports: `Struct`, the entry shape; its relations are the child modules.

pub mod Bump;

pub mod Member;

pub mod Notes;

pub mod Plan;

/// One release: the version, the crates that carry it, the notes.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The version every manifest will hold.
	pub Version:String,

	/// Every member that declares its own version, with the one it holds.
	pub Crates:Vec<Member::Struct>,

	/// The changelog entries the history holds, newest first.
	pub Notes:Vec<String>,
}
