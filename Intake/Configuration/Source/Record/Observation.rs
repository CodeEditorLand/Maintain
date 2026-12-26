//! # Intake::Record::Observation: what an Element actually emitted
//!
//! ## Contract
//!
//! - `Struct`: what an Element actually emitted, as observed by an independent
//!   parser.
//!
//! ## Limits
//!
//! - One leaf of `Intake::Record`; the parent module owns the shared contract.

/// What an Element actually emitted, as observed by an independent parser.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Struct {

	/// The protocol schema identity.
	pub Schema:String,

	/// `Materialized` is the only stage a build script can establish.
	pub Stage:String,

	/// The build identity the observation is scoped to.
	pub Context:Context,

	/// The offer that was realized.
	pub Offer:String,

	/// The generator source identity.
	pub GeneratorSource:String,

	/// The digest of the artifact bytes.
	pub ArtifactHash:String,

	/// The generated artifact bytes.
	pub Artifact:String,

	/// The public surface, sorted. Syntactic only: never a qualification.
	pub Surface:Vec<String>,
}

use serde::{Deserialize, Serialize};

use crate::Record::Context::Struct as Context;
