//! # Query::Input: the identity record, as a tracked input
//!
//! ## What this is
//!
//! One Salsa input holding one identity record. Changing the record is the only
//! way to invalidate the queries that read it.
//!
//! ## Why it exists
//!
//! Salsa invalidates from inputs, and the capture is the only thing that reads
//! the world. Putting the record here means the boundary between "what the
//! build observed" and "what the build derived" is a type, not a convention.
//!
//! ## What it refuses
//!
//! - A capture inside a query: the input is set by the caller, so no tracked
//!   function performs I/O.
//! - A partial record: the input carries the whole record, so a query cannot
//!   read half of it and memoise an answer about the other half.

/// One identity record, tracked.
#[salsa::input]
pub struct Struct {
	/// The record the build captured.
	pub Record:crate::Identity::Struct,
}
