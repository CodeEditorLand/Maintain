//! # Script::Release::Sign::Host::Desktop: The desktop copy the shell made when `CopyToDesktop` was set.

/// The desktop copy the shell made when `CopyToDesktop` was set.
pub(crate) fn Fn(
	LandRoot:&Path,

	Entitlements:&Path,

	App:&Path,

	AppName:&str,

	Identity:&str,

	HardenedRuntime:bool,

	DryRun:bool,
) -> ErrorResultType<()> {

	let At =
		PathBuf::from(M!(Hosted::Environment::Read::String("HOME") |> Default))
			.join("Desktop")
			.join(AppName);

	println!("sign\tdesktop\t{}", At.display());

	if !DryRun {
		match fs::remove_dir_all(&At) {
			Ok(()) => {},

			Err(Cause) => {
				if Cause.kind() != std::io::ErrorKind::NotFound {
					return Err(RuntimeErrorEnum::IO(Cause));
				}
			},
		}
	}

	crate::Script::Release::Sign::Support::Copy::CopyTree::Fn(
		App, &At, DryRun,
	)?;

	crate::Script::Release::Sign::Verify::Strip::Fn(LandRoot, &At, DryRun)?;

	match crate::Script::Release::Sign::Verify::Sign::Fn(
		LandRoot,

		Entitlements,

		&At,

		Identity,

		HardenedRuntime,

		DryRun,
	) {
		Ok(()) => {},

		Err(_) => {
			println!("sign\tdesktop\twarning: re-sign failed");
		},
	}

	Ok(())
}

use std::{
	fs,
	path::{
		Path,
		PathBuf,
	},
};

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};
