//! # Intake::Record::ConsumerProjection: a realization selected for one consumer
//!
//! ## Contract
//!
//! - `Struct`: a realization selected for one downstream consumer.
//!
//! ## Limits
//!
//! - One leaf of `Intake::Record`; the parent module owns the shared contract.

/// A realization selected for one downstream consumer.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Struct {

	/// The protocol schema identity.
	pub Schema:String,

	/// The downstream consumer's build identity.
	pub Consumer:Context,

	/// The hash of the consumer's `Require` document.
	pub RequireHash:String,

	/// The producer receipt.
	pub Receipt:String,

	/// The map identity.
	pub Map:String,

	/// The producer's build identity.
	pub Producer:Context,

	/// The pinned upstream revision.
	pub Revision:String,

	/// The demand name.
	pub Demand:String,

	/// The digest of the artifact bytes.
	pub ArtifactHash:String,

	/// The public surface, sorted.
	pub Surface:Vec<String>,

	/// The realization stage.
	pub Stage:String,
}

use serde::{Deserialize, Serialize};

use crate::Record::Context::Struct as Context;
