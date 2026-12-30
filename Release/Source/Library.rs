//! # Release: one release and the three steps that produce it
//!
//! ## Contract
//!
//! - `Struct { Version, Crates, Notes }`: one release's target version, the
//!   member manifests that declare a version, and the changelog entries newest
//!   first.
//! - `MUST` carry only data: no function, file read or process spawn lives here
//!   (mechanism: type).
//!
//! ## Limits
//!
//! - Does not read or write manifests or history; `Bump`, `Note` and `Plan` own
//!   those operations.
//! - Does not refuse a write on its own; `Release::Plan` checks `Apply`.
//! - Does not derive a version; it arrives from the caller.

#[macro_use]
pub mod Lexeme;

pub mod Bump;

pub mod Member;

pub mod Note;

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
