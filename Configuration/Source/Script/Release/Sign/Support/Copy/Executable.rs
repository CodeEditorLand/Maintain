//! # Script::Release::Sign::Support::Copy::Executable: Mark one copied binary executable.

/// Mark one copied binary executable.
pub(crate) fn Fn(At:&Path, DryRun:bool) -> ErrorResultType<()> {

	println!("sign\texecutable\t{}", At.display());

	if DryRun {
		return Ok(());
	}

	#[cfg(unix)]
	{
		let mut Permissions = fs::metadata(At).map_err(RuntimeErrorEnum::IO)?.permissions();

		Permissions.set_mode(0o755);

		fs::set_permissions(At, Permissions).map_err(RuntimeErrorEnum::IO)?;

		use std::os::unix::fs::PermissionsExt;
	}

	Ok(())
}

use std::{
	fs,
	path::Path,
};

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};
