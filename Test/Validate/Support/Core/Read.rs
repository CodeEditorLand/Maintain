//! # Test::Validate::Support::Core::Read: Read one repository-relative file from the Land root.

/// Read one repository-relative file from the Land root.
pub(crate) fn Fn(Relative: &str) -> String {
	std::fs::read_to_string(Root().join(Relative))
		.expect("read repository file")
}

use crate::Support::Core::Root::Fn as Root;
