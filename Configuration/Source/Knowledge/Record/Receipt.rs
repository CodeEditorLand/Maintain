//! # Knowledge::Record::Receipt: what a generation actually produced
//!
//! ## Contract
//!
//! - `Type`: one generation attempt: schema, attempt digest, element,
//!   projection, operation, artifact, bytes, status and evidence.
//! - `Status` names what the attempt did: `Generated` or `Unchanged`.
//! - `MUST` name `Artifact` relative to the Land root, not as a host path.
//! - Refuses a timestamp or a host path field: neither exists (mechanism:
//!   type).
//!
//! ## Limits
//!
//! - Does not reject an empty `Artifact` or `Evidence`, nor a `Status` outside
//!   the two known values.
//! - Does not record compilation; a build's result is a separate receipt.
//!
//! Because: a file on disk may be stale, partial or from another run, and a
//! receipt binds the attempt to the artifact it names.
//!
//! Schema index: this file declares its children and owns `Type`.

#[path = "Receipt/ImplCanonicalSealed.rs"]
pub mod ImplCanonicalSealed;

#[path = "Receipt/ImplCanonicalValue.rs"]
pub mod ImplCanonicalValue;

/// One generation attempt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {

	/// The record schema this value is written against.
	pub Schema:String,

	/// The digest of the artifact this attempt produced.
	pub Attempt:String,

	/// The Element that produced it.
	pub Element:String,

	/// The projection it belongs to.
	pub Projection:String,

	/// The operation it concerns.
	pub Operation:String,

	/// The artifact, relative to the Land root.
	pub Artifact:String,

	/// The artifact's size in bytes.
	pub Bytes:u64,

	/// What the attempt did: `Generated` or `Unchanged`.
	pub Status:String,

	/// The derivation that produced it.
	pub Evidence:String,
}

use serde::{Deserialize, Serialize};
