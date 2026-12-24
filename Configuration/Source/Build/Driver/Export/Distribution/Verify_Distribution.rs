//! # Build::Driver::Export::Distribution::Verify_Distribution: Verify the pre-existing distribution artefacts a configured `binary` block

use std::{collections::HashMap, path::PathBuf};
use crate::Build::Driver::Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome};

use self::Fn as Verify_Distribution;
use crate::Build::Driver::Export::Contract::Context::Struct as Context;
use crate::Build::Driver::Export::Hook::Resolve::Fn as Resolve;
use crate::Build::Driver::Export::Hook::Derive::Fn as Derive;
use crate::Build::Driver::Export::Hook::Compile::Fn as Compile;
use crate::Build::Driver::Export::Hook::Stage::Fn as Stage;
use crate::Build::Driver::Export::Hook::Build::Fn as Build;
use crate::Build::Driver::Export::Hook::Package::Fn as Package;
use crate::Build::Driver::Export::Bundle::NonEmpty::Fn as NonEmpty;
use crate::Build::Driver::Export::Bundle::Distribution_Configured::Fn as Distribution_Configured;
use crate::Build::Driver::Export::Bundle::Tier::Fn as Tier;
use crate::Build::Driver::Export::Bundle::Bundle_Path::Fn as Bundle_Path;
use crate::Build::Driver::Export::Bundle::Find_App::Fn as Find_App;
use crate::Build::Driver::Export::Bundle::Find_Files::Fn as Find_Files;
use crate::Build::Driver::Export::Distribution::Verify_Command::Fn as Verify_Command;
use crate::Build::Driver::Export::Distribution::Updater_Manifest::Fn as Updater_Manifest;
use crate::Build::Driver::Export::Store::Locked::Fn as Locked;
use crate::Build::Driver::Export::Store::Retry::Fn as Retry;
use crate::Build::Driver::Export::Store::Absent::Fn as Absent;
use crate::Build::Driver::Export::Store::Refresh_Derived::Fn as Refresh_Derived;
use crate::Build::Driver::Export::Store::Refresh_Store::Fn as Refresh_Store;
use crate::Build::Driver::Export::Hook::Verify::Fn as Verify;
use crate::Build::Driver::Export::Hook::Settle::Fn as Settle;
use crate::Build::Driver::Export::Pipeline::Handler_For::Fn as Handler_For;
use crate::Build::Driver::Export::Pipeline::Run::Fn as Run;

/// Verify the pre-existing distribution artefacts a configured `binary` block
/// asks for: the platform signature, the macOS notarization ticket and the
/// updater manifest structure.
///
/// `Configuration::Binary::{Sign,Notarize,Updater}` are declared settings and
/// the scripts `Script::Release::Sign`, `Script::Release::Notarize` and `Script::Release::Updater` produce
/// the artefacts they name. When a credential or key is filled in, silently
/// packaging an unsigned, unnotarized or non-updating artefact would
/// misrepresent the configuration, so the hook verifies the artefact on its own
/// host and refuses naming the setting when the check fails or the host cannot
/// perform it. Empty placeholder values (the shipped configuration has empty
/// identities, certificates, thumbprints, GPG keys, Apple IDs, API-key fields
/// and updater pubkey) are treated as "not configured".
pub(crate) fn Fn(
	Context:&Context,

	Path:&std::path::Path,
) -> Result<(), String> {
	let Some(Binary) = &Context.Config.Binary else {
		return Ok(());
	};

	if Context.Profile == "web-browser" && Distribution_Configured(Context) {
		return Err(String::from(
			"binary distribution settings are configured but the web-browser \
			 profile produces no Tauri bundle to verify; clear binary.sign, \
			 binary.notarize and binary.updater or build a desktop profile",
		));
	}

	if let Some(Sign) = &Binary.Sign {
		if let Some(MacOS) = &Sign.MacOS {
			if NonEmpty(&MacOS.Identity) {
				if std::env::consts::OS != "macos" {
					return Err(format!(
						"binary.sign.macos.identity is set but a macOS signature \
						 can only be verified on macOS (host: {}); run `Maintain \
						 Script Sign` on macOS",
						std::env::consts::OS
					));
				}

				let App = Find_App(Path).ok_or_else(|| {
					format!(
						"binary.sign.macos.identity is set but no .app bundle \
						 was found at {} to verify",
						Path.display()
					)
				})?;

				Verify_Command(
					Context,
					"binary.sign.macos.identity is set",
					"codesign",
					&[
						"--verify",
						"--deep",
						"--strict",
						"--verbose",
						"2",
						&App.display().to_string(),
					],
				)?;
			}
		}

		if let Some(Windows) = &Sign.Windows {
			let Configured =
				NonEmpty(&Windows.Certificate) || NonEmpty(&Windows.Thumbprint);

			if Configured {
				if std::env::consts::OS != "windows" {
					return Err(format!(
						"binary.sign.windows is configured but a Windows \
						 signature can only be verified on Windows (host: {}); \
						 run `Maintain Script Sign` on Windows",
						std::env::consts::OS
					));
				}

				let Installer = Find_Files(Path, &["exe", "msi"])
					.into_iter()
					.next()
					.ok_or_else(|| {
						format!(
							"binary.sign.windows is configured but no \
							 .exe/.msi installer was found at {} to verify",
							Path.display()
						)
					})?;

				Verify_Command(
					Context,
					"binary.sign.windows is configured",
					"signtool",
					&["verify", "/pa", &Installer.display().to_string()],
				)?;
			}
		}

		if let Some(Linux) = &Sign.Linux {
			if NonEmpty(&Linux.GPGKey) {
				if std::env::consts::OS != "linux" {
					return Err(format!(
						"binary.sign.linux.gpg_key is set but a Linux package \
						 signature can only be verified on Linux (host: {}); run \
						 `Maintain Script Sign` on Linux",
						std::env::consts::OS
					));
				}

				let Packages = Find_Files(Path, &["deb", "rpm", "appimage"]);

				if Packages.is_empty() {
					return Err(format!(
						"binary.sign.linux.gpg_key is set but no \
						 .deb/.rpm/.AppImage package was found at {} to verify",
						Path.display()
					));
				}

				for Package in &Packages {
					let Signature =
						PathBuf::from(format!("{}.asc", Package.display()));

					if !Signature.is_file() {
						return Err(format!(
							"binary.sign.linux.gpg_key is set but the package {} \
							 has no detached signature {}; run `Maintain Script \
							 Sign`",
							Package.display(),
							Signature.display()
						));
					}

					Verify_Command(
						Context,
						"binary.sign.linux.gpg_key is set",
						"gpg",
						&[
							"--verify",
							&Signature.display().to_string(),
							&Package.display().to_string(),
						],
					)?;
				}
			}
		}
	}

	if let Some(Notarize) = &Binary.Notarize {
		if let Some(MacOS) = &Notarize.MacOS {
			let Configured = NonEmpty(&MacOS.AppleID)
				|| NonEmpty(&MacOS.TeamID)
				|| NonEmpty(&MacOS.KeyPath)
				|| NonEmpty(&MacOS.KeyID)
				|| NonEmpty(&MacOS.Issuer);

			if Configured {
				if std::env::consts::OS != "macos" {
					return Err(format!(
						"binary.notarize.macos is configured but a notarization \
						 ticket can only be verified on macOS (host: {}); run \
						 `Maintain Script Notarize` on macOS",
						std::env::consts::OS
					));
				}

				let App = Find_App(Path).ok_or_else(|| {
					format!(
						"binary.notarize.macos is configured but no .app bundle \
						 was found at {} to verify",
						Path.display()
					)
				})?;

				Verify_Command(
					Context,
					"binary.notarize.macos is configured",
					"xcrun",
					&["stapler", "validate", &App.display().to_string()],
				)?;
			}
		}
	}

	if let Some(Updater) = &Binary.Updater {
		if Updater.Enabled == Some(true) && NonEmpty(&Updater.Pubkey) {
			let Manifest = Updater_Manifest(Context).ok_or_else(|| {
				String::from(
					"binary.updater is enabled with a pubkey but the bundle \
					 root is absent; run `Maintain Build` and `Maintain Script \
					 Updater` first",
				)
			})?;

			if !Manifest.is_file() {
				return Err(format!(
					"binary.updater is enabled with a pubkey but no updater \
					 manifest exists at {}; run `Maintain Script Updater` \
					 after the bundle build",
					Manifest.display()
				));
			}

			let Text = std::fs::read_to_string(&Manifest).map_err(|Cause| {
				format!(
					"binary.updater manifest unreadable at {}: {Cause}",
					Manifest.display()
				)
			})?;

			let Value:serde_json::Value =
				serde_json::from_str(&Text).map_err(|Cause| {
					format!(
						"binary.updater manifest is not valid JSON at {}: {Cause}",
						Manifest.display()
					)
				})?;

			let Version = Value
				.get("version")
				.and_then(|Each| Each.as_str())
				.is_some_and(|Each| !Each.trim().is_empty());

			if !Version {
				return Err(format!(
					"binary.updater manifest at {} has no version",
					Manifest.display()
				));
			}

			let Platforms = Value
				.get("platforms")
				.and_then(|Each| Each.as_object())
				.filter(|Each| !Each.is_empty());

			let Some(Platforms) = Platforms else {
				return Err(format!(
					"binary.updater manifest at {} has no platforms",
					Manifest.display()
				));
			};

			for (Name, Entry) in Platforms {
				let Url = Entry
					.get("url")
					.and_then(|Each| Each.as_str())
					.is_some_and(|Each| !Each.trim().is_empty());

				let Signature = Entry
					.get("signature")
					.and_then(|Each| Each.as_str())
					.is_some_and(|Each| !Each.trim().is_empty());

				if !Url || !Signature {
					return Err(format!(
						"binary.updater manifest at {} has an incomplete \
						 platform `{Name}`; url and signature are required",
						Manifest.display()
					));
				}
			}
		}
	}

	Ok(())
}
