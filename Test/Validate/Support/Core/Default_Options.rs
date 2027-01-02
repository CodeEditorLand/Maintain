//! # Test::Validate::Support::Core::Default_Options: Default validator options rooted at the Land workspace.

/// Default validator options rooted at the Land workspace.
pub(crate) fn Fn() -> Options::ValidateModelOptionsRow {
	Options::ValidateModelOptionsRow {
		Root: Some(Root()),
		..Options::ValidateModelOptionsRow::default()
	}
}

use ::ValidateModel::Options;

use crate::Support::Core::Root::Fn as Root;
