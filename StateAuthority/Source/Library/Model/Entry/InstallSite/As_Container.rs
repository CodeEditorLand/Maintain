//! # StateAuthority::Model::Entry::InstallSite::As_Container: wrap one InstallSite row as a canonical Container row

impl super::Struct::Struct {
	/// Wraps this row as one canonical Container row.
	pub fn As_Container(&self) -> InstallSiteContainer {
		InstallSiteContainer::From_Body(
			format!("InstallSite:{}", self.Path),
			self.clone(),
		)
	}
}

use super::Type::Type as InstallSiteContainer;
