//! # Script::Release::Sign::Host::Linux: the Linux signing flow: `gpg --detach-sign` and `gpg --verify` over the packages in `bundle/deb`, `bundle/rpm` and `bundle/appimage`

/// The Linux signing flow: `gpg --detach-sign` and `gpg --verify` over the
/// packages in `bundle/deb`, `bundle/rpm` and `bundle/appimage`.
pub(crate) fn Fn(
	LandRoot: &Path,

	Mountain: &Path,

	Level: &str,

	Binary: Option<&::ConfigurationCore::Binary::ConfigurationCoreBinary>,

	DryRun: bool,
) -> ErrorResultType<()> {
	let Settings = Binary
		.and_then(|Each| Each.Sign.as_ref())
		.and_then(|Each| Each.Linux.as_ref());

	let Key = Settings
		.and_then(|Each| Each.GPGKey.as_deref())
		.filter(|Each| !Each.trim().is_empty())
		.ok_or_else(|| {
			RuntimeErrorEnum::Refused(String::from(
				"binary.sign.linux.gpg_key is not set; gpg signing needs a key id",
			))
		})?;

	let Password = match Settings
		.and_then(|Each| Each.GPGPassphraseEnvironmentVariable.as_deref())
		.filter(|Each| !Each.trim().is_empty())
	{
		Some(Name) => {
			let Value = Hosted::Environment::Read::String(Name)
				.filter(|Each| !Each.is_empty());

			Some(Value.ok_or_else(|| {
				RuntimeErrorEnum::Refused(format!(
					"binary.sign.linux.gpg_passphrase_env names `{Name}` but \
					 that environment variable is unset or empty"
				))
			})?)
		},

		None => None,
	};

	let Bundle = Mountain.join("Target").join(Level).join("bundle");

	let Packages = crate::Script::Release::Sign::Locate::Find_Files::Fn(
		&[Bundle.join("deb"), Bundle.join("rpm"), Bundle.join("appimage")],
		&["deb", "rpm", "appimage"],
	)?;

	if Packages.is_empty() {
		println!(
			"sign\tskipped\tno .deb/.rpm/.AppImage in {}",
			Bundle.display()
		);

		return Ok(());
	}

	for Package in &Packages {
		let Signature = PathBuf::from(format!("{}.asc", Package.display()));

		println!("sign\tgpg\t{}", Package.display());

		let mut Arguments: Vec<String> = vec![
			"--batch".to_string(),
			"--yes".to_string(),
			"--armor".to_string(),
			"--detach-sign".to_string(),
			"--local-user".to_string(),
			Key.to_string(),
		];

		if let Some(Password) = &Password {
			Arguments.push("--pinentry-mode".to_string());

			Arguments.push("loopback".to_string());

			Arguments.push("--passphrase".to_string());

			Arguments.push(Password.clone());
		}

		Arguments.push("--output".to_string());

		Arguments.push(Signature.display().to_string());

		Arguments.push(Package.display().to_string());

		crate::Script::Release::Sign::Support::Command::Run_Redacted::Fn(
			LandRoot,
			"gpg",
			&Arguments,
			&{
				let Eliminated: Vec<String> =
					Password.iter().cloned().collect();

				Eliminated
			},
			DryRun,
		)?;

		crate::Script::Release::Sign::Support::Command::Run::Fn(
			LandRoot,
			"gpg",
			&[
				"--verify".to_string(),
				Signature.display().to_string(),
				Package.display().to_string(),
			],
			DryRun,
		)?;
	}

	Ok(())
}

use std::path::{Path, PathBuf};

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
use ::Runtime::Command;
