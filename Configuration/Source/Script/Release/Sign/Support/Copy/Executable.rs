//! # Script::Release::Sign::Support::Copy::Executable: Mark one copied binary executable.

use std::{
	fs,
	path::{Path, PathBuf},
};

use crate::Runtime::{
	Command,
	Error::{Enum, Result::Type},
};

/// Mark one copied binary executable.
pub(crate) fn Fn(At:&Path, DryRun:bool) -> Type<()> {
	println!("sign\texecutable\t{}", At.display());

	if DryRun {
		return Ok(());
	}

	#[cfg(unix)]
	{
		use std::os::unix::fs::PermissionsExt;

		let mut Permissions = fs::metadata(At).map_err(Enum::IO)?.permissions();

		Permissions.set_mode(0o755);

		fs::set_permissions(At, Permissions).map_err(Enum::IO)?;
	}

	Ok(())
}
