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
pub struct ReleaseRelease {

	/// The version every manifest will hold.
	pub Version: String,

	/// Every member that declares its own version, with the one it holds.
	pub Crates: Vec<Member::ReleaseMember>,

	/// The changelog entries the history holds, newest first.
	pub Notes: Vec<String>,
}

/// Validates one ReleaseRelease row: Version is required.
pub fn Validate_ReleaseRelease(Body: &ReleaseRelease) -> Result<(), String> {

	if Body.Version.trim().is_empty() {
		return Err(String::from("ReleaseReleaseRelease: Version is required"));
	}

	Ok(())
}

// Canonical ReleaseReleaseRelease Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ReleaseReleaseKind,

	"ReleaseReleaseRelease",

	ReleaseRelease,

	Columns = ["Version", "Crates", "Notes"],

	Validate = Validate_ReleaseRelease
);

/// Canonical Container row for one ReleaseRelease.
pub type ReleaseReleaseContainer = Carrier::Row<ReleaseReleaseKind>;

impl ReleaseRelease {

	/// Wraps this ReleaseRelease row as one canonical Container row.
	pub fn As_Container(&self) -> ReleaseReleaseContainer {
		ReleaseReleaseContainer::From_Body(
			format!("ReleaseReleaseRelease:{}", self.Version),

			self.clone(),
		)
	}
}
