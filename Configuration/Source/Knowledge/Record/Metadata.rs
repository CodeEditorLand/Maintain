//! # Knowledge::Record::Metadata: what wrote a database and what it covers
//!
//! ## Contract
//!
//! - `Type`: the identity of one knowledge database: record schema, scope,
//!   derivation and projection.
//! - `MUST` name the derivation that produced the records.
//! - Refuses a timestamp or a path: neither field exists (mechanism: type).
//!
//! ## Limits
//!
//! - Does not reject an empty `Schema`, `Scope`, `Derivation` or `Projection`;
//!   the caller supplies them.
//!
//! Because: a reader that opens a file without this record cannot tell a Map
//! from a Plan, or one projection from another.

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
