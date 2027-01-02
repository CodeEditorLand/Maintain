//! # StateAuthority::Model::Report::Summary::As_Container: wrap one Summary row as a canonical Container row

impl super::Struct::Struct {
	/// Wraps this summary as one canonical Container row.
	pub fn As_Container(&self) -> SummaryContainer {
		SummaryContainer::From_Body(
			String::from("StateAuthority:Summary"),
			self.clone(),
		)
	}
}

use super::Type::Type as SummaryContainer;
