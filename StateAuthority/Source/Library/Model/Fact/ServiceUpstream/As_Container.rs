//! # StateAuthority::Model::Fact::ServiceUpstream::As_Container: wrap one ServiceUpstream row as a canonical Container row

impl super::Struct::Struct {
	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> ServiceUpstreamContainer {
		ServiceUpstreamContainer::From_Body(
			format!("ServiceUpstream:{}", self.Table),
			self.clone(),
		)
	}
}

use super::Type::Type as ServiceUpstreamContainer;
