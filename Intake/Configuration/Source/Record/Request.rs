//! # Intake::Record::Request: one construction request
//!
//! ## Contract
//!
//! - `RecordRequestEnum`: one construction request, tagged `Query`, `Export` or
//!   `Consume`.
//!
//! ## Limits
//!
//! - One leaf of `Intake::Record`; the parent module owns the shared contract.

/// One construction request.
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "Kind", deny_unknown_fields)]
pub enum RecordRequestEnum {
	/// Ask Maintain for a construction declared in a `Require` document.
	Query {
		/// The build identity the request is scoped to.
		Context: Context,

		/// The `Require` document text.
		Require: String,

		/// The demand name inside the requirement.
		Demand: String,
	},

	/// Return the bytes an Element actually generated.
	Export {
		/// The build identity the request is scoped to.
		Context: Context,

		/// The offer the Element realizes.
		Offer: String,

		/// The generator source identity.
		GeneratorSource: String,

		/// The generated artifact bytes.
		Artifact: String,
	},

	/// Ask for a realization selected for a downstream consumer.
	Consume {
		/// The build identity the request is scoped to.
		Context: Context,

		/// The `Require` document text.
		Require: String,

		/// The receipt of the producer.
		Receipt: String,
	},
}

use serde::{Deserialize, Serialize};

use crate::Record::Context::RecordContextRow as Context;
