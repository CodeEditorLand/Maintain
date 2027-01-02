//! # StateAuthority::Model::Fact::Projection::Struct: the Projection row

/// One Sky projection row of a state domain.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	pub Component: String,

	pub Path: String,

	pub Role: String,

	pub Gate: GateFact,

	pub TaskOwnerPredicate: Option<String>,
}

use crate::Model::Fact::GateFact::Struct::Struct as GateFact;
