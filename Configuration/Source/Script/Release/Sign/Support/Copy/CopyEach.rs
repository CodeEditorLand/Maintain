//! # Script::Release::Sign::Support::Copy::CopyEach: Copy one path, recursing when it is a directory.

/// Copy one path, recursing when it is a directory.
pub(crate) fn Fn(From:&Path, To:&Path) -> ErrorResultType<()> {

	if fs::metadata(From).map_err(RuntimeErrorEnum::IO)?.is_dir() {
		fs::create_dir_all(To)?;

		for Each in fs::read_dir(From).map_err(RuntimeErrorEnum::IO)? {
			let Entry = Each.map_err(RuntimeErrorEnum::IO)?;

			crate::Script::Release::Sign::Support::Copy::CopyEach::Fn(
				&Entry.path(),

				&To.join(Entry.file_name()),
			)?;
		}

		return Ok(());
	}

	fs::copy(From, To).map(|_| ()).map_err(RuntimeErrorEnum::IO)
}

use std::{
	fs,
	path::Path,
};

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};
