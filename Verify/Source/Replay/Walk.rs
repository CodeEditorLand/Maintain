//! # Verify::Replay::Walk: add every file below one directory to a map
//!
//! ## Contract
//!
//! - `Fn(Base, One, Into)`: adds every file below `One` to `Into`, keyed by its
//!   path relative to `Base` with `\\` normalised to `/`.
//!
//! ## Limits
//!
//! - A read failure is `Fault::VerifyFaultEnum::Read` through
//!   `Hosted::Walk::FilesAnyResult`.

/// Add every file below `One` to `Into`, keyed by its path relative to
/// `Base` with `\\` normalised to `/`.
pub(crate) fn Fn(
	Base: &Path,

	One: &Path,

	Into: &mut BBTreeMap<String, PathBuf>,
) -> Result<(), Fault::VerifyFaultEnum> {
	for Path in Hosted::Walk::FilesAnyResult::Fn(One, &[])
		.map_err(Fault::VerifyFaultEnum::Read)?
	{
		let Relative = Hosted::Path::Relative_Or::Fn(Base, &Path);

		Into.insert(Relative, Path);
	}

	Ok(())
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use super::super::Fault;
