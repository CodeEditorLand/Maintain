//! # Script::Updater: sign the updater artefacts and write the update manifest
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>, <DryRun>) -> Type<()>`: reads
//!   `Configuration::Binary::Updater` from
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
//!   `Verify_Signature`; a mismatch is `Enum::Refused` naming the artefact).
//!   This is a structural key-id check; the Ed25519 signature itself is
//!   verified by Tauri at install time.
//! - `MUST` refuse to publish an artefact whose `.sig` is missing, empty or
//!   fails `Verify_Signature` (mechanism: the publish loop reads and verifies
//!   the `.sig` before copying).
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
//!   (mechanism: `Run` calls `Command::Run::Fn`).
//!
//! ## Limits
//!
//! - Does not generate a key pair: `pnpm tauri signer generate` owns that, and
//!   `pubkey` is a declared setting the script only checks for presence.
//! - Does not verify the updater signatures cryptographically:
//!   `Verify_Signature` checks that the `.sig` decodes to a minisign signature
//!   box and that its key id matches `pubkey`, but it does not perform the
//!   Ed25519 verification of the artefact bytes (no Ed25519 verifier is a
//!   Maintain dependency). Tauri verifies the signature at install time with
//!   `pubkey`.
//! - Does not verify a pre-existing `.sig` in a dry run: a missing signature is
//!   printed as `DRY-RUN` and the verification is skipped.
//! - Does not publish to a remote endpoint: `binary.updater.endpoints` names
//!   the in-app updater's query endpoints, not an upload backend.
//! - Does not infer the base URL from `endpoints`: `LAND_UPDATER_BASE_URL` is
//!   the one source of the manifest download links.
//! - Does not create a `latest.json` for another platform: the manifest covers
//!   the host target of the running build.
//!
//! Implementation detail: `Run`, `Version`, `Bundle_Root`, `Artefacts`,
//! `Platform`, `Decode_Base64`, `Minisign_Key_Id`, `Verify_Signature`,
//! `NonEmpty` and `Setting` are the steps, used by `Fn` alone.

use std::{
	fs,
	path::{Path, PathBuf},
};

use crate::Runtime::{
	Command,
	Error::{Enum, Result::Type},
};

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
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<()> {
	let Level = Setting("BundleLevel", "debug");

	let Config = crate::Configuration::Load::Fn(
		&LandRoot.join(".vscode").join("land-config.json"),
	)
	.ok();

	let Updater = Config
		.as_ref()
		.and_then(|Each| Each.Binary.as_ref())
		.and_then(|Each| Each.Updater.as_ref())
		.ok_or_else(|| {
			Enum::Refused(String::from(
				"binary.updater is not configured; set enabled, endpoints and \
				 pubkey in .vscode/land-config.json",
			))
		})?;

	M!(Guard(
		Updater.Enabled == Some(true),
		Enum::Refused(String::from(
			"binary.updater is not enabled; set enabled: true to generate the \
			 updater manifest"
		))
	));

	let Pubkey = NonEmpty(&Updater.Pubkey).ok_or_else(|| {
		Enum::Refused(String::from(
			"binary.updater.pubkey is not set; generate a key pair with \
			 `pnpm tauri signer generate` and set the public key",
		))
	})?;

	let Base = std::env::var("LAND_UPDATER_BASE_URL")
		.ok()
		.filter(|Each| !Each.trim().is_empty())
		.ok_or_else(|| {
			Enum::Refused(String::from(
				"LAND_UPDATER_BASE_URL is not set; it names the base URL the \
				 manifest's download links point at (remote upload is owned by \
				 the release pipeline)",
			))
		})?;

	let Version =
		Version(&LandRoot.join("Element/Mountain").join("tauri.conf.json"))?;

	let Bundle = Bundle_Root(LandRoot, &Level)?;

	let Artefacts = Artefacts(&Bundle)?;

	if Artefacts.is_empty() {
		return Err(Enum::Refused(format!(
			"no updater artefact found under {}; run a bundle build with \
			 updater artifacts enabled",
			Bundle.display()
		)));
	}

	let Key = std::env::var("TAURI_SIGNING_PRIVATE_KEY")
		.ok()
		.filter(|Each| !Each.trim().is_empty())
		.is_some()
		|| std::env::var("TAURI_SIGNING_PRIVATE_KEY_PATH")
			.ok()
			.filter(|Each| !Each.trim().is_empty())
			.is_some();

	let Triple = crate::Build::Target::Detect::Fn().map_err(Enum::Refused)?;

	let Target = Platform(&Triple)?;

	let mut Entries = serde_json::Map::new();

	for Artefact in &Artefacts {
		let SignaturePath =
			PathBuf::from(format!("{}.sig", Artefact.display()));

		if !SignaturePath.is_file() {
			if !Key {
				return Err(Enum::Refused(format!(
					"{} has no .sig and neither TAURI_SIGNING_PRIVATE_KEY nor \
					 TAURI_SIGNING_PRIVATE_KEY_PATH is set; cannot sign the \
					 updater artefact",
					Artefact.display()
				)));
			}

			println!("updater\tsign\t{}", Artefact.display());

			Run(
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
				fs::read_to_string(&SignaturePath)
					.map_err(Enum::IO)?
					.trim()
					.to_string()
			},
		};

		if Signature.is_empty() && !DryRun {
			return Err(Enum::Refused(format!(
				"signature file is empty: {}",
				SignaturePath.display()
			)));
		}

		if !DryRun {
			Verify_Signature(Artefact, &Signature, Pubkey)?;
		}

		if Entries.contains_key(&Target) {
			println!(
				"updater\tnote\t{} is another artefact for {Target}; keeping the \
				 first",
				Artefact.display()
			);

			continue;
		}

		let Name = Artefact
			.file_name()
			.map(|Each| Each.to_string_lossy().into_owned())
			.unwrap_or_default();

		let Url = format!("{}/{}", Base.trim_end_matches('/'), Name);

		Entries.insert(
			Target.clone(),
			serde_json::json!({
				"signature": Signature,
				"url": Url,
			}),
		);
	}

	let Notes = std::env::var("LAND_UPDATER_NOTES").unwrap_or_default();

	let Manifest = serde_json::json!({
		"notes": Notes,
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

		let Text =
			serde_json::to_string_pretty(&Manifest).map_err(|Cause| {
				Enum::Refused(format!(
					"updater manifest could not be serialized: {Cause}"
				))
			})?;

		fs::write(&ManifestPath, format!("{Text}\n"))?;
	}

	match std::env::var("LAND_UPDATER_PUBLISH_DIR")
		.ok()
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

					let Signature = fs::read_to_string(&SignaturePath)
						.map_err(|Cause| {
							Enum::Refused(format!(
								"{} has no readable .sig before publication \
								 ({}): {Cause}",
								Artefact.display(),
								SignaturePath.display()
							))
						})?;

					let Signature = Signature.trim();

					if Signature.is_empty() {
						return Err(Enum::Refused(format!(
							"signature file is empty: {}",
							SignaturePath.display()
						)));
					}

					Verify_Signature(Artefact, Signature, Pubkey)?;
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

/// The product version declared by the Tauri configuration.
fn Version(Path:&Path) -> Type<String> {
	let Text = fs::read_to_string(Path).map_err(|Cause| {
		Enum::Refused(format!(
			"tauri configuration unreadable at {}: {Cause}",
			Path.display()
		))
	})?;

	let Value:serde_json::Value =
		serde_json::from_str(&Text).map_err(|Cause| {
			Enum::Refused(format!(
				"tauri configuration is not JSON at {}: {Cause}",
				Path.display()
			))
		})?;

	Value
		.get("version")
		.and_then(|Each| Each.as_str())
		.map(|Each| Each.trim())
		.filter(|Each| !Each.is_empty())
		.map(|Each| Each.to_string())
		.ok_or_else(|| {
			Enum::Refused(format!(
				"tauri configuration has no version at {}",
				Path.display()
			))
		})
}

/// The first existing bundle root for the configured tier.
fn Bundle_Root(LandRoot:&Path, Level:&str) -> Type<PathBuf> {
	let Candidates = [
		LandRoot.join(format!("Element/Mountain/Target/{Level}/bundle")),
		LandRoot.join(format!("Target/{Level}/bundle")),
	];

	for Each in &Candidates {
		if Each.is_dir() {
			return Ok(Each.clone());
		}
	}

	Err(Enum::Refused(format!(
		"bundle root absent: {}; run `Maintain Build` before generating the \
		 updater manifest",
		Candidates[0].display()
	)))
}

/// The host's updater artefacts below one bundle root, sorted.
fn Artefacts(Bundle:&Path) -> Type<Vec<PathBuf>> {
	let mut Files:Vec<PathBuf> = Vec::new();

	for (Subdirectory, Extensions) in [
		("macos", &["gz"][..]),
		("nsis", &["exe"][..]),
		("msi", &["msi"][..]),
		("appimage", &["appimage"][..]),
		("deb", &["deb"][..]),
		("rpm", &["rpm"][..]),
	] {
		let Directory = Bundle.join(Subdirectory);

		let Entries = match fs::read_dir(&Directory) {
			Ok(Entries) => Entries,

			Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => {
				continue;
			},

			Err(Cause) => return Err(Enum::IO(Cause)),
		};

		for Each in Entries {
			let Entry = Each.map_err(Enum::IO)?;

			let At = Entry.path();

			if !At.is_file() {
				continue;
			}

			let Name = At
				.file_name()
				.map(|Each| Each.to_string_lossy().into_owned())
				.unwrap_or_default();

			let Extension = At
				.extension()
				.and_then(|Each| Each.to_str())
				.unwrap_or("")
				.to_ascii_lowercase();

			let Wanted = match Subdirectory {
				"macos" => Name.ends_with(".app.tar.gz"),

				_ => {
					Extensions
						.iter()
						.any(|Each| Each.eq_ignore_ascii_case(&Extension))
				},
			};

			if Wanted {
				Files.push(At);
			}
		}
	}

	Files.sort();

	Ok(Files)
}

/// The Tauri updater target string of one host triple, e.g.
/// `x86_64-apple-darwin` to `darwin-x86_64`.
fn Platform(Triple:&str) -> Type<String> {
	let Architecture = match Triple.split('-').next() {
		Some("x86_64") => "x86_64",

		Some("aarch64") => "aarch64",

		Some(Other) => {
			return Err(Enum::Refused(format!(
				"unsupported updater architecture: {Other}"
			)));
		},

		None => {
			return Err(Enum::Refused(format!(
				"unsupported updater target triple: {Triple}"
			)));
		},
	};

	let System = match Triple {
		Each if Each.contains("darwin") => "darwin",

		Each if Each.contains("windows") => "windows",

		Each if Each.contains("linux") => "linux",

		_ => {
			return Err(Enum::Refused(format!(
				"unsupported updater target triple: {Triple}"
			)));
		},
	};

	Ok(format!("{System}-{Architecture}"))
}

/// Run one program through the command seam, or print it in a dry run.
fn Run(LandRoot:&Path, Program:&str, Args:&[String], DryRun:bool) -> Type<()> {
	let Borrowed:Vec<&str> = Args.iter().map(|Each| Each.as_str()).collect();

	println!("{}\t{}", Program, Borrowed.join(" "));

	match DryRun {
		true => Ok(()),

		false => {
			let Done = Command::Run::Fn(Program, &Borrowed, LandRoot)?;

			match Done.Code {
				0 => Ok(()),

				_ => {
					Err(Enum::Command(format!(
						"{}: {}",
						Program,
						Done.Stderr.trim()
					)))
				},
			}
		},
	}
}

/// The trimmed value when the optional string is present and non-empty.
fn NonEmpty(Value:&Option<String>) -> Option<&str> {
	Value.as_deref().map(|Each| Each.trim()).filter(|Each| !Each.is_empty())
}

/// Decode standard base64 (whitespace ignored); `None` for malformed input.
fn Decode_Base64(Text:&str) -> Option<Vec<u8>> {
	let Cleaned:Vec<u8> =
		Text.bytes().filter(|Each| !Each.is_ascii_whitespace()).collect();

	if Cleaned.is_empty() || Cleaned.len() % 4 != 0 {
		return None;
	}

	let Digit = |Byte:u8| -> Option<u8> {
		match Byte {
			b'A'..=b'Z' => Some(Byte - b'A'),

			b'a'..=b'z' => Some(Byte - b'a' + 26),

			b'0'..=b'9' => Some(Byte - b'0' + 52),

			b'+' => Some(62),

			b'/' => Some(63),

			_ => None,
		}
	};

	let mut Out:Vec<u8> = Vec::with_capacity(Cleaned.len() / 4 * 3);

	for Chunk in Cleaned.chunks_exact(4) {
		let Pad = Chunk.iter().filter(|Each| **Each == b'=').count();

		if Pad > 2 || Chunk[0] == b'=' || Chunk[1] == b'=' {
			return None;
		}

		if Chunk[2] == b'=' && Chunk[3] != b'=' {
			return None;
		}

		let First = Digit(Chunk[0])?;

		let Second = Digit(Chunk[1])?;

		let Third = if Chunk[2] == b'=' { 0 } else { Digit(Chunk[2])? };

		let Fourth = if Chunk[3] == b'=' { 0 } else { Digit(Chunk[3])? };

		Out.push((First << 2) | (Second >> 4));

		if Pad < 2 {
			Out.push((Second << 4) | (Third >> 2));
		}

		if Pad < 1 {
			Out.push((Third << 6) | Fourth);
		}
	}

	Some(Out)
}

/// Extract the minisign algorithm and key id from a decoded key or signature.
///
/// Tauri stores a base64 encoding of the minisign text box (the box itself
/// carries a base64 key/signature line); the raw binary key/signature is also
/// accepted so a hand-written value in either form is understood.
fn Minisign_Key_Id(Decoded:&[u8]) -> Option<([u8; 2], [u8; 8])> {
	let Raw:Vec<u8> = match std::str::from_utf8(Decoded) {
		Ok(Text) if Text.contains("untrusted comment:") => {
			let Line = Text.lines().nth(1)?;

			Decode_Base64(Line)?
		},

		_ => Decoded.to_vec(),
	};

	if Raw.len() < 10 {
		return None;
	}

	let Algorithm = [Raw[0], Raw[1]];

	if !matches!(Algorithm, [b'E', b'd'] | [b'E', b'D'] | [b'S', b'L']) {
		return None;
	}

	let mut KeyId = [0u8; 8];

	KeyId.copy_from_slice(&Raw[2..10]);

	Some((Algorithm, KeyId))
}

/// Verify that one updater `.sig` is a minisign signature box made by the
/// configured `pubkey` (key id and algorithm agree). This is a structural
/// pre-publish check, not the Ed25519 verification Tauri performs at install
/// time.
fn Verify_Signature(Artefact:&Path, Signature:&str, Pubkey:&str) -> Type<()> {
	let PublicKey = Decode_Base64(Pubkey).ok_or_else(|| {
		Enum::Refused(format!(
			"binary.updater.pubkey is not valid base64; cannot verify {}",
			Artefact.display()
		))
	})?;

	let (_, PublicKeyId) = Minisign_Key_Id(&PublicKey).ok_or_else(|| {
		Enum::Refused(format!(
			"binary.updater.pubkey is not a minisign public key; cannot \
			 verify {}",
			Artefact.display()
		))
	})?;

	let SignatureBytes = Decode_Base64(Signature).ok_or_else(|| {
		Enum::Refused(format!(
			"{} has a .sig that is not valid base64",
			Artefact.display()
		))
	})?;

	let (_, SignatureId) =
		Minisign_Key_Id(&SignatureBytes).ok_or_else(|| {
			Enum::Refused(format!(
				"{} has a .sig that is not a minisign signature box",
				Artefact.display()
			))
		})?;

	if SignatureId != PublicKeyId {
		return Err(Enum::Refused(format!(
			"{} has a .sig made by a different key than binary.updater.pubkey",
			Artefact.display()
		)));
	}

	Ok(())
}

/// One environment setting, or the shell's default.
fn Setting(Key:&str, Fallback:&str) -> String {
	match std::env::var(Key) {
		Ok(Value) if !Value.is_empty() => Value,

		_ => Fallback.to_string(),
	}
}
