//! # Script::Release::Sign::Host::MacOS: The macOS signing flow: entitlements, Air copy, `xattr`, `codesign` and

/// The macOS signing flow: entitlements, Air copy, `xattr`, `codesign` and
/// verification.
pub(crate) fn Fn(
	LandRoot:&Path,

	Mountain:&Path,

	Level:&str,

	Binary:Option<&::ConfigurationCore::Binary::ConfigurationCoreBinary>,

	DryRun:bool,
) -> ErrorResultType<()> {

	let SignSettings = Binary
		.and_then(|Each| Each.Sign.as_ref())
		.and_then(|Each| Each.MacOS.as_ref());

	let Entitlements = match SignSettings
		.and_then(|Each| Each.Entitlements.as_deref())
		.filter(|Each| !Each.trim().is_empty())

	{
		Some(Configured) => {
			let Path = Path::new(Configured);

			if Path.is_absolute() {
				Path.to_path_buf()
			} else {
				Mountain.join(Path)
			}
		},

		None => Mountain.join("Entitlements.plist"),
	};

	let Identity = SignSettings
		.and_then(|Each| Each.Identity.as_deref())
		.filter(|Each| !Each.trim().is_empty())
		.unwrap_or("-");

	let HardenedRuntime =
		SignSettings.and_then(|Each| Each.HardenedRuntime).unwrap_or(false);

	M!(Guard(
		Entitlements.is_file(),

		RuntimeErrorEnum::Refused(format!(
			"Entitlements.plist not found at {}",

			Entitlements.display()
		))
	));

	let Entitlements_File = fs::File::open(&Entitlements).map_err(RuntimeErrorEnum::IO)?;

	match plist::from_reader::<_, plist::Value>(Entitlements_File) {
		Ok(_) => {},

		Err(Cause) => {
			return Err(RuntimeErrorEnum::Refused(format!(
				"{} failed to parse: {}",

				Entitlements.display(),

				Cause
			)));
		},
	}

	let Bundle = Mountain.join("Target").join(Level).join("bundle/macos");

	let App = M!(Take_Some_Or(
		crate::Script::Release::Sign::Locate::Find::Fn(&Bundle)?,

		App,

		{
			println!("sign\tskipped\tno .app in {}", Bundle.display());

			return Ok(());
		}
	));

	let AppName = match App.file_name() {
		Some(Name) => Name.to_string_lossy().into_owned(),

		None => "App.app".to_string(),
	};

	// The Air binary carries the host executable suffix (`Air.exe` on Windows)
	// while the bundle resource keeps the same name the runtime resolves.
	let AirName = format!("Air{}", std::env::consts::EXE_SUFFIX);

	let Air = LandRoot.join("Element/Air/Target").join(Level).join(&AirName);

	if Air.is_file() {
		println!("sign\tair\t{}", Air.display());

		let At = App.join("Contents/Resources").join(&AirName);

		crate::Script::Release::Sign::Support::Copy::Copy::Fn(
			&Air, &At, DryRun,
		)?;

		crate::Script::Release::Sign::Support::Copy::Executable::Fn(
			&At, DryRun,
		)?;
	} else {
		println!("sign\tair\tmissing {}", Air.display());
	}

	println!("sign\tsign\t{} ({})", AppName, Level);

	crate::Script::Release::Sign::Verify::Strip::Fn(LandRoot, &App, DryRun)?;

	crate::Script::Release::Sign::Verify::Sign::Fn(
		LandRoot,

		&Entitlements,

		&App,

		Identity,

		HardenedRuntime,

		DryRun,
	)?;

	crate::Script::Release::Sign::Verify::VerifySignature::Fn(
		LandRoot, &App, DryRun,
	)?;

	if SignSettings.and_then(|Each| Each.GatekeeperAssess).unwrap_or(false) {
		crate::Script::Release::Sign::Verify::Assess::Fn(
			LandRoot, &App, DryRun,
		)?;
	}

	if Hosted::Environment::Read::String("CopyToDesktop").is_some() {
		crate::Script::Release::Sign::Host::Desktop::Fn(
			LandRoot,

			&Entitlements,

			&App,

			&AppName,

			Identity,

			HardenedRuntime,

			DryRun,
		)?;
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
