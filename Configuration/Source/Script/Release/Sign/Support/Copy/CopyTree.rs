//! # Script::Release::Sign::Support::Copy::CopyTree: Copy one tree, creating every parent directory.

/// Copy one tree, creating every parent directory.
pub(crate) fn Fn(From: &Path, To: &Path, DryRun: bool) -> ErrorResultType<()> {
	println!("sign\tcopy\t{} -> {}", From.display(), To.display());

	match DryRun {
		true => Ok(()),

		false => {
			crate::Script::Release::Sign::Support::Copy::CopyEach::Fn(From, To)
		},
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;
