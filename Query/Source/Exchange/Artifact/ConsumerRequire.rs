//! # Query::Exchange::Artifact::ConsumerRequire: a downstream Element's stored selection

/// A downstream Element's stored selection.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::Exchange) struct ArtifactConsumerRequire {
	/// The consumer Require version; only `1` is accepted.
	pub Version: u32,

	/// The consuming Element's name.
	pub Element: String,

	/// The Element that produced the observation.
	pub Producer: String,

	/// The demand name the offer answers.
	pub Demand: String,

	/// The required observation stage (`Materialized`).
	pub Stage: String,
}

use serde::Deserialize;
