//! # Knowledge::Record::Metadata: what wrote a database and what it covers
//!
//! ## What this is
//!
//! The identity of one knowledge database: the record schema it holds, the
//! scope it belongs to, the derivation that produced it and the projection it
//! belongs to.
//!
//! ## Why it exists
//!
//! A reader that opens a file without this record cannot tell a Map from a
//! Plan, or a Plan built from one projection from a Plan built from another.
//! The record is the file's own statement about itself, and its digest is the
//! key the reader is opened with.
//!
//! ## What it refuses
//!
//! - A timestamp: the identity of a database does not move with the clock.
//! - A path: a checkout that moved did not become another database.
//! - An unstated derivation: a record that cannot name what produced it is not
//!   reusable evidence.

use serde::{Deserialize, Serialize};

use crate::Identity::Canonical;

/// The identity of one knowledge database.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	/// The record schema this database holds.
	pub Schema:String,

	/// The scope this database belongs to.
	pub Scope:String,

	/// What produced the records.
	pub Derivation:String,

	/// Which projection the records were selected for.
	pub Projection:String,
}

impl Canonical::sealed::Sealed for Type {}

impl Canonical::Value for Type {}
