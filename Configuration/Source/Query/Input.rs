//! # Query::Input: the identity record, as a tracked input
//!
//! ## Contract
//!
//! - `Struct { Record }`: one Salsa input carrying the whole `Identity::Struct`
//!   record.
//! - `MUST` be set by the caller, so no tracked query performs I/O (mechanism:
//!   `#[salsa::input]` type).
//! - Refuses a partial record: the input carries the whole record (mechanism:
//!   type - one `Record` field).
//!
//! ## Limits
//!
//! - Does not capture or validate the record; the caller supplies it.
//! - Does not guarantee invalidation beyond changing the input value; Salsa
//!   owns that.

/// One identity record, tracked.
#[salsa::input]
pub struct Struct {

	/// The record the build captured.
	pub Record:crate::Identity::Struct,
}
