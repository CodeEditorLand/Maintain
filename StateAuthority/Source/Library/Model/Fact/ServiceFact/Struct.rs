//! # StateAuthority::Model::Fact::ServiceFact::Struct: the ServiceFact row

/// One `__CEL_SERVICES__` bag key and its upstream service fact.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	pub BagKey: String,

	pub Present: bool,

	pub Upstream: Option<ServiceUpstream>,
}

use crate::Model::Fact::ServiceUpstream::Struct::Struct as ServiceUpstream;
