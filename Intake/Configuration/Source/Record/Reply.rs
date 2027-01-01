//! # Intake::Record::Reply: one answer to one request
//!
//! ## Contract
//!
//! - `RecordReply`: one answer to one request, tagged `Offered`, `Observed` or
//!   `Projected`.
//!
//! ## Limits
//!
//! - One leaf of `Intake::Record`; the parent module owns the shared contract.

/// One answer to one request.
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "Kind", deny_unknown_fields)]
pub enum RecordReply {
	/// The offer derived for a query.
	Offered {
		/// The content address of the reply record.
		Identity: String,

		/// The derived offer.
		Offer: Offer,
	},

	/// The observation of an export.
	Observed {
		/// The content address of the reply record.
		Identity: String,

		/// The map identity.
		Map: String,

		/// The observed artifact.
		Observation: Observation,
	},

	/// The projection selected for a consume request.
	Projected {
		/// The content address of the reply record.
		Identity: String,

		/// The consumer projection.
		Projection: ConsumerProjection,
	},
}

use serde::{Deserialize, Serialize};

use crate::Record::{
	ConsumerProjection::RecordConsumerProjection as ConsumerProjection,
	Observation::RecordObservation as Observation,
	Offer::RecordOffer as Offer,
};
