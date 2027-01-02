//! # Test::Validate::Support::Selection::Names: Project selected entries to their names.

/// Project selected entries to their names.
pub(crate) fn Fn(List:&[Select::Selected]) -> Vec<String> {

	List.iter().map(|Each| Each.Name.clone()).collect()
}

use LibraryMaintain::Validate::Select;
