//! # Query::Exchange::Record::Reconciled: the reconciled observation

/// The reconciled observation: what an Element actually produced.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::Exchange) struct RecordReconciled {
	/// The schema identifier the reconciled record carries.
	pub Schema: String,

	/// The content identity of the observation receipt.
	pub Receipt: String,

	/// The content identity of the offer the observation answers.
	pub Offer: String,

	/// The build context that produced the observation.
	pub Producer: Context,

	/// The pinned upstream commit ID the offer was derived at.
	pub Revision: String,

	/// The SHA-256 identity of the artifact bytes.
	pub ArtifactHash: String,

	/// The public surface observed in the artifact.
	pub Surface: Vec<String>,

	/// The stage the observation records (`Materialized`).
	pub Stage: String,
}

use serde::{Deserialize, Serialize};
use Intake::Record::Context::RecordContextRow as Context;
