//! # Knowledge::Record::Receipt: what a generation actually produced
//!
//! ## What this is
//!
//! One attempt, stated as a record: the operation it concerns, the artifact it
//! wrote, how many bytes, the status, and the derivation that produced it.
//!
//! ## Why it exists
//!
//! A generated file on disk is not evidence that the generator succeeded: the
//! file may be stale, partial or from another run. A receipt binds the attempt
//! to the artifact it names, so a later epoch can tell "this was produced" from
//! "this exists".
//!
//! ## What it refuses
//!
//! - A timestamp: the record does not move with the clock.
//! - A host path: the artifact is named relative to the Land root.
//! - A claim about compilation: this receipt records generation, and a build's
//!   own result is a separate receipt with a separate producer.

use serde::{Deserialize, Serialize};

use crate::Identity::Canonical;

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

impl Canonical::sealed::Sealed for Type {}

impl Canonical::Value for Type {}
