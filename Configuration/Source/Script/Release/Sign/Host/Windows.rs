//! # Script::Release::Sign::Host::Windows: the Windows signing flow: `signtool sign` and `signtool verify` over the installers in `bundle/nsis` and `bundle/msi`

/// The Windows signing flow: `signtool sign` and `signtool verify` over the
/// installers in `bundle/nsis` and `bundle/msi`.
pub(crate) fn Fn(
	LandRoot: &Path,

	Mountain: &Path,

	Level: &str,

	Binary: Option<&::ConfigurationCore::Binary::ConfigurationCoreBinary>,

	DryRun: bool,
) -> ErrorResultType<()> {
	let Settings = Binary
		.and_then(|Each| Each.Sign.as_ref())
		.and_then(|Each| Each.Windows.as_ref());

	let Certificate = Settings
		.and_then(|Each| Each.Certificate.as_deref())
		.map(str::trim)
		.filter(|Each| !Each.is_empty())
		.map(|Each| {
			crate::Script::Release::Sign::Locate::Resolve::Fn(Mountain, Each)
		});

	let Thumbprint = Settings
		.and_then(|Each| Each.Thumbprint.as_deref())
		.map(str::trim)
		.filter(|Each| !Each.is_empty())
		.map(str::to_string);

	if Certificate.is_none() && Thumbprint.is_none() {
		return Err(RuntimeErrorEnum::Refused(String::from(
			"binary.sign.windows.certificate and binary.sign.windows.thumbprint \
			 are both unset; signtool signing needs a certificate file or a \
			 certificate-store thumbprint",
		)));
	}

	if let Some(Certificate) = &Certificate {
		M!(Guard(
			Certificate.is_file(),
			RuntimeErrorEnum::Refused(format!(
				"binary.sign.windows.certificate does not exist: {}",
				Certificate.display()
			))
		));
	}

	let Timestamp = Settings
		.and_then(|Each| Each.TimestampServer.as_deref())
		.filter(|Each| !Each.trim().is_empty());

	if let (Some(Server), Some(Allowed)) = (
		Timestamp,
		Settings
			.and_then(|Each| Each.TsaCanOnlyAccessURLs.as_deref())
			.filter(|Each| !Each.is_empty()),
	) {
		if !Allowed.iter().any(|Each| Each.as_str() == Server) {
			return Err(RuntimeErrorEnum::Refused(format!(
				"binary.sign.windows.timestamp_server `{Server}` is not in \
				 tsa_can_only_access_urls"
			)));
		}
	}

	let Password =
		Hosted::Environment::Read::String("LAND_WINDOWS_CERTIFICATE_PASSWORD")
			.filter(|Each| !Each.is_empty());

	let Bundle = Mountain.join("Target").join(Level).join("bundle");

	let Installers = crate::Script::Release::Sign::Locate::Find_Files::Fn(
		&[Bundle.join("nsis"), Bundle.join("msi")],
		&["exe", "msi"],
	)?;

	if Installers.is_empty() {
		println!(
			"sign\tskipped\tno .exe/.msi installer in {}",
			Bundle.display()
		);

		return Ok(());
	}

	for Installer in &Installers {
		println!("sign\tsigntool\t{}", Installer.display());

		let mut Arguments: Vec<String> =
			vec!["sign".to_string(), "/fd".to_string(), "SHA256".to_string()];

		if let Some(Certificate) = &Certificate {
			Arguments.push("/f".to_string());

			Arguments.push(Certificate.display().to_string());
		}

		if let Some(Thumbprint) = &Thumbprint {
			Arguments.push("/sha1".to_string());

			Arguments.push(Thumbprint.clone());
		}

		if let Some(Server) = Timestamp {
			Arguments.push("/tr".to_string());

			Arguments.push(Server.to_string());

			Arguments.push("/td".to_string());

			Arguments.push("SHA256".to_string());
		}

		// `/p` unlocks a certificate file passed with `/f`; a certificate-store
		// thumbprint needs no password, so a stray environment value is not
		// forwarded in that mode.
		if let (Some(Password), Some(_)) = (&Password, &Certificate) {
			Arguments.push("/p".to_string());

			Arguments.push(Password.clone());
		}

		Arguments.push(Installer.display().to_string());

		crate::Script::Release::Sign::Support::Command::Run_Redacted::Fn(
			LandRoot,
			"signtool",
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
			"signtool",
			&[
				"verify".to_string(),
				"/pa".to_string(),
				Installer.display().to_string(),
			],
			DryRun,
		)?;
	}

	Ok(())
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
use ::Runtime::Command;
