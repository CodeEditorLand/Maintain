//! # Script::Release::Updater: sign the updater artefacts and write the update manifest
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>, <DryRun>) -> Type<()>`: reads
//!   `ConfigurationCore::Binary::Updater` from
//!   `<LandRoot>/.vscode/land-config.json`, requires `enabled: true` and a
//!   non-empty `pubkey`, reads the product version from
//!   `Element/Mountain/tauri.conf.json`, finds the host's updater artefacts
//!   under `bundle/{macos,nsis,msi,appimage,deb,rpm}`, signs each artefact
//!   without a `.sig` through `pnpm tauri signer sign --app-version <version>`,
//!   reads and verifies each `<artefact>.sig` (see the verification bullet),
//!   and writes `bundle/updater/latest.json` with `version`, `notes`,
//!   `pub_date` and one `platforms.<target>` entry (`url`, `signature`) per
//!   host target.
//! - `MUST` refuse an absent or disabled `binary.updater`, an empty `pubkey`
//!   and an unset `LAND_UPDATER_BASE_URL` naming the setting (mechanism:
//!   `Enum::Refused`).
//! - `MUST` refuse an artefact without a `.sig` when neither
//!   `TAURI_SIGNING_PRIVATE_KEY` nor `TAURI_SIGNING_PRIVATE_KEY_PATH` is set
//!   (mechanism: `Enum::Refused` naming the variables).
//! - `MUST` refuse an empty `.sig` file, a missing
//!   `Element/Mountain/tauri.conf.json` version and a bundle root with no
//!   updater artefact (mechanism: `Enum::Refused`).
//! - `MUST` verify every signature before it enters the manifest or the publish
//!   directory: the `.sig` text must base64-decode to a minisign signature box
//!   whose key id and algorithm match the configured `pubkey` (mechanism:
//!   `Decode::Verify_Signature::Fn`; a mismatch is `Enum::Refused` naming the
//!   artefact). This is a structural key-id check; the Ed25519 signature itself
//!   is verified by Tauri at install time.
//! - `MUST` refuse to publish an artefact whose `.sig` is missing, empty or
//!   fails `Decode::Verify_Signature::Fn` (mechanism: the publish loop reads
//!   and verifies the `.sig` before copying).
//! - `MUST` keep one entry per host updater target: a second artefact for the
//!   same target is skipped with a printed note (mechanism: `Entries` is keyed
//!   by the target string).
//! - `MUST` derive the manifest URL from `LAND_UPDATER_BASE_URL` and the
//!   artefact file name (mechanism: `format!("{}/{}",
//!   Base.trim_end_matches('/'), Name)`).
//! - When `LAND_UPDATER_PUBLISH_DIR` is set, `MUST` copy the manifest, every
//!   artefact and every `.sig` into that directory; when it is unset, the
//!   script prints that publication was skipped and leaves the manifest in the
//!   bundle (mechanism: the `LAND_UPDATER_PUBLISH_DIR` branch).
//! - `MUST NOT` upload to a remote backend: remote publication is the release
//!   pipeline's step, and the printed note names it (mechanism: no network call
//!   exists in this module).
//! - `MUST NOT` write the manifest or copy a publication file when `<DryRun>`
//!   is true (mechanism: the `DryRun` checks around `fs::write` and
//!   `fs::copy`).
//! - `MUST` route `pnpm tauri signer sign` through `Runtime::Command`
//!   (mechanism: `Command::Run::Fn` calls `Command::Run::Fn`).
//!
//! ## Limits
//!
//! - Does not generate a key pair: `pnpm tauri signer generate` owns that, and
//!   `pubkey` is a declared setting the script only checks for presence.
//! - Does not verify the updater signatures cryptographically:
//!   `Decode::Verify_Signature::Fn` checks that the `.sig` decodes to a
//!   minisign signature box and that its key id matches `pubkey`, but it does
//!   not perform the Ed25519 verification of the artefact bytes (no Ed25519
//!   verifier is a Maintain dependency). Tauri verifies the signature at
//!   install time with `pubkey`.
//! - Does not verify a pre-existing `.sig` in a dry run: a missing signature is
//!   printed as `DRY-RUN` and the verification is skipped.
//! - Does not publish to a remote endpoint: `binary.updater.endpoints` names
//!   the in-app updater's query endpoints, not an upload backend.
//! - Does not infer the base URL from `endpoints`: `LAND_UPDATER_BASE_URL` is
//!   the one source of the manifest download links.
//! - Does not create a `latest.json` for another platform: the manifest covers
//!   the host target of the running build.
//!
//! Implementation detail: `Command::Run::Fn`, `Bundle::Version::Fn`,
//! `Bundle::Bundle_Root::Fn`, `Bundle::Artefacts::Fn`, `Bundle::Platform::Fn`,
//! `Decode::Decode_Base64::Fn`, `Decode::Minisign_Key_ID::Fn`,
//! `Decode::Verify_Signature::Fn`, `Command::NonEmpty::Fn` and
//! `Command::Setting::Fn` are the steps, used by `Fn` alone.

pub mod Bundle;

pub mod Command;

pub mod Decode;

/// Sign the updater artefacts and write the update manifest.
///
/// # Errors
///
/// Returns `Enum::Refused` when the updater is not configured or enabled, the
/// public key or base URL is missing, the product version cannot be read, no
/// artefact exists or an artefact has no signature and no signing key is set;
/// when a `.sig` is not a minisign signature box or was made by a different
/// key than `pubkey` (manifest and publish both refuse);
/// `Enum::IO` when an artefact, signature or manifest cannot be read or
/// written; and `Enum::Command` when `pnpm tauri signer sign` cannot start or
/// exits non-zero.
pub fn Fn(LandRoot: &Path, DryRun: bool) -> ErrorResultType<()> {
	let Level = crate::Script::Release::Updater::Command::Setting::Fn(
		"BundleLevel",
		"debug",
	);

	let Config = crate::Configuration::Load::Fn(
		&LandRoot.join(crate::Configuration::Load::Config_File),
	)
	.ok();

	let Updater = Config
		.as_ref()
		.and_then(|Each| Each.Binary.as_ref())
		.and_then(|Each| Each.Updater.as_ref())
		.ok_or_else(|| {
			RuntimeErrorEnum::Refused(format!(
				"binary.updater is not configured; set enabled, endpoints and \
				 pubkey in {}",
				crate::Configuration::Load::Config_File
			))
		})?;

	M!(Guard(
		Updater.Enabled == Some(true),
		RuntimeErrorEnum::Refused(String::from(
			"binary.updater is not enabled; set enabled: true to generate the \
			 updater manifest"
		))
	));

	let Pubkey =
		crate::Script::Release::Updater::Command::NonEmpty::Fn(&Updater.Pubkey)
			.ok_or_else(|| {
				RuntimeErrorEnum::Refused(String::from(
					"binary.updater.pubkey is not set; generate a key pair with \
			 `pnpm tauri signer generate` and set the public key",
				))
			})?;

	let Base = Hosted::Environment::Read::String("LAND_UPDATER_BASE_URL")
		.filter(|Each| !Each.trim().is_empty())
		.ok_or_else(|| {
			RuntimeErrorEnum::Refused(String::from(
				"LAND_UPDATER_BASE_URL is not set; it names the base URL the \
				 manifest's download links point at (remote upload is owned by \
				 the release pipeline)",
			))
		})?;

	let Version = crate::Script::Release::Updater::Bundle::Version::Fn(
		&LandRoot.join("Element/Mountain").join("tauri.conf.json"),
	)?;

	let Bundle = crate::Script::Release::Updater::Bundle::Bundle_Root::Fn(
		LandRoot, &Level,
	)?;

	let Artefacts =
		crate::Script::Release::Updater::Bundle::Artefacts::Fn(&Bundle)?;

	if Artefacts.is_empty() {
		return Err(RuntimeErrorEnum::Refused(format!(
			"no updater artefact found under {}; run a bundle build with \
			 updater artifacts enabled",
			Bundle.display()
		)));
	}

	let Key = Hosted::Environment::Read::String("TAURI_SIGNING_PRIVATE_KEY")
		.filter(|Each| !Each.trim().is_empty())
		.is_some()
		|| Hosted::Environment::Read::String("TAURI_SIGNING_PRIVATE_KEY_PATH")
			.filter(|Each| !Each.trim().is_empty())
			.is_some();

	let Triple =
		::BuildTarget::Detect::Fn().map_err(RuntimeErrorEnum::Refused)?;

	let Target =
		crate::Script::Release::Updater::Bundle::Platform::Fn(&Triple)?;

	let mut Entries = serde_json::Map::new();

	for Artefact in &Artefacts {
		let SignaturePath =
			PathBuf::from(format!("{}.sig", Artefact.display()));

		if !SignaturePath.is_file() {
			if !Key {
				return Err(RuntimeErrorEnum::Refused(format!(
					"{} has no .sig and neither TAURI_SIGNING_PRIVATE_KEY nor \
					 TAURI_SIGNING_PRIVATE_KEY_PATH is set; cannot sign the \
					 updater artefact",
					Artefact.display()
				)));
			}

			println!("updater\tsign\t{}", Artefact.display());

			crate::Script::Release::Updater::Command::Run::Fn(
				LandRoot,
				"pnpm",
				&[
					"tauri".to_string(),
					"signer".to_string(),
					"sign".to_string(),
					"--app-version".to_string(),
					Version.clone(),
					Artefact.display().to_string(),
				],
				DryRun,
			)?;
		}

		let Signature = match DryRun && !SignaturePath.is_file() {
			true => String::from("DRY-RUN"),

			false => {
				Hosted::Scan::File::Text(&SignaturePath)
					.map_err(RuntimeErrorEnum::IO)?
					.trim()
					.to_string()
			},
		};

		if Signature.is_empty() && !DryRun {
			return Err(RuntimeErrorEnum::Refused(format!(
				"signature file is empty: {}",
				SignaturePath.display()
			)));
		}

		if !DryRun {
			crate::Script::Release::Updater::Decode::Verify_Signature::Fn(
				Artefact, &Signature, Pubkey,
			)?;
		}

		if Entries.contains_key(&Target) {
			println!(
				"updater\tnote\t{} is another artefact for {Target}; keeping the \
				 first",
				Artefact.display()
			);

			continue;
		}

		Entries.insert(
			Target.clone(),
			serde_json::json!({
				"signature": Signature,
				"url": format!("{}/{}", Base.trim_end_matches('/'), Artefact
			.file_name()
			.map(|Each| Each.to_string_lossy().into_owned())
			.unwrap_or_default()),
			}),
		);
	}

	let Manifest = serde_json::json!({
		"notes": Hosted::Environment::Read::String("LAND_UPDATER_NOTES")
			.unwrap_or_default(),
		"platforms": serde_json::Value::Object(Entries),
		"pub_date": chrono::Utc::now()
			.to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
		"version": Version,
	});

	let ManifestPath = Bundle.join("updater").join("latest.json");

	println!("updater\tmanifest\t{}", ManifestPath.display());

	if !DryRun {
		if let Some(Parent) = ManifestPath.parent() {
			fs::create_dir_all(Parent)?;
		}

		fs::write(
			&ManifestPath,
			Hosted::Line::End::Fn(
				&serde_json::to_string_pretty(&Manifest).map_err(|Cause| {
					RuntimeErrorEnum::Refused(format!(
						"updater manifest could not be serialized: {Cause}"
					))
				})?,
			),
		)?;
	}

	match Hosted::Environment::Read::String("LAND_UPDATER_PUBLISH_DIR")
		.filter(|Each| !Each.trim().is_empty())
	{
		Some(Directory) => {
			let Publish = PathBuf::from(Directory);

			println!("updater\tpublish\t{}", Publish.display());

			if !DryRun {
				// Verify every artefact's signature before touching the publish
				// directory: a refusal leaves the staged directory as it was.
				for Artefact in &Artefacts {
					let SignaturePath =
						PathBuf::from(format!("{}.sig", Artefact.display()));

					let Signature = Hosted::Scan::File::Text(&SignaturePath)
						.map_err(|Cause| {
							RuntimeErrorEnum::Refused(format!(
								"{} has no readable .sig before publication \
								 ({}): {Cause}",
								Artefact.display(),
								SignaturePath.display()
							))
						})?;

					let Signature = Signature.trim();

					if Signature.is_empty() {
						return Err(RuntimeErrorEnum::Refused(format!(
							"signature file is empty: {}",
							SignaturePath.display()
						)));
					}

					crate::Script::Release::Updater::Decode::Verify_Signature::Fn(Artefact, Signature, Pubkey)?;
				}

				fs::create_dir_all(&Publish)?;

				fs::copy(&ManifestPath, Publish.join("latest.json"))?;

				for Artefact in &Artefacts {
					let Name = Artefact
						.file_name()
						.map(|Each| Each.to_string_lossy().into_owned())
						.unwrap_or_default();

					let SignaturePath =
						PathBuf::from(format!("{}.sig", Artefact.display()));

					fs::copy(Artefact, Publish.join(Name.as_str()))?;

					fs::copy(
						&SignaturePath,
						Publish.join(format!("{Name}.sig")),
					)?;
				}
			}
		},

		None => {
			println!(
				"updater\tpublish\tskipped (set LAND_UPDATER_PUBLISH_DIR to \
				 stage files; remote upload is owned by the release pipeline)"
			);
		},
	}

	Ok(())
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
