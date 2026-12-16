//! # Query::Build: the build key, as a tracked query
//!
//! ## What this is
//!
//! One tracked function: the build key of one input record, derived by the same
//! `Identity::Fingerprint` the bootstrap build script calls, and returned as a
//! `Digest` rather than as text.
//!
//! ## Why it exists
//!
//! This is the seam the two architectures share. The pure path calls the kernel
//! directly and the query path calls it through Salsa, and because both call
//! the same function the keys are equal by construction - which a test asserts
//! rather than assumes.
//!
//! ## What it refuses
//!
//! - Its own hashing: the key is `Identity::Fingerprint::Fn`, never a second
//!   implementation.
//! - A stored result: nothing is cached to disk, so a fresh database recomputes
//!   and must agree.
//! - A projection: this query answers for the whole record; the console string
//!   is a rendering and lives in `Identity::Render`.
//! - A string key: a `Digest` cannot be a truncated or malformed one, so the
//!   query cannot memoise something the kernel would refuse.

/// The build key of one record.
#[salsa::tracked]
pub fn Fn(
	Database:&dyn Store::Query::Database::Db,

	Input:super::Input::Struct,
) -> crate::Identity::Digest::Type {
	crate::Identity::Fingerprint::Fn(Input.Record(Database))
}
