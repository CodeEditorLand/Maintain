//! # Query::Build: the build key, as a tracked query
//!
//! ## Contract
//!
//! - `Fn(Database, Input) -> Digest::Type`: the tracked build key of one input
//!   record, computed by `Identity::Fingerprint::Fn(Input.Record(Database))`.
//! - `MUST` equal the pure `Identity::Fingerprint` result for the same record
//!   (mechanism: the same function call).
//! - Refuses its own hashing, a stored result, a projection and a string key
//!   (mechanism: `Digest::Type` return and a single call to the kernel).
//!
//! ## Limits
//!
//! - Does not cache to disk; a fresh database recomputes and must agree.
//! - Does not render the digest as console text; `Identity::Render` owns that.
//! - Does not answer for a projection; it covers the whole record.
//!
//! Because: the pure path and the query path share one kernel call, so the keys
//! are equal by construction rather than by assumption.

/// The build key of one record.
#[salsa::tracked]
pub fn Fn(
	Database: &dyn Store::Inventory::Query::Database::Trait::QueryDatabase,

	Input: super::Input::QueryInputRow,
) -> Identity::Digest::IdentityDigest {

	Identity::Fingerprint::Fn(Input.Record(Database))
}
