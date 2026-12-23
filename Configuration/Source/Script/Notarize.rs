//! # Script::Notarize: notarize and staple the built macOS bundle
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>, <DryRun>) -> Type<()>`: on macOS, reads
//!   `Configuration::Binary::Notarize::MacOS` from
//!   `<LandRoot>/.vscode/land-config.json`, zips the `.app` in `bundle/macos`
//!   with `ditto`, submits the zip with
//!   `xcrun notarytool submit <zip> ... --wait --output-format json` with
//!   either Apple-ID credentials (`--apple-id <id> --password <secret>
//!   --team-id <team>`) or an App Store Connect API key (`--key <key_path>
//!   --key-id <key_id> --issuer <issuer>`), refuses unless the JSON status is
//!   `Accepted`, then staples with `xcrun stapler staple`, validates with
//!   `xcrun stapler validate` and assesses with `spctl --assess`.
//! - `MUST` refuse a host that is not macOS (mechanism: the
//!   `cfg!(target_os = "macos")` guard in `Fn`).
//! - `MUST` refuse an absent `binary.notarize.macos` block, a missing
//!   `apple_id`, `team_id` or `password_env` when no API-key field is set, a
//!   `password_env` whose environment variable is unset or empty, and a
//!   missing `key_path`, `key_id` or `issuer` (or a `key_path` that does not
//!   exist) when any API-key field is set (mechanism: `Enum::Refused` naming
//!   the setting). The API-key flow uses `--key`, `--key-id` and `--issuer`
//!   instead of the Apple-ID flags.
//! - `MUST NOT` store the password: the configuration names the environment
//!   variable and the value is read at run time (mechanism: the field is the
//!   variable name and `Fn` reads it with `std::env::var`).
//! - `MUST NOT` print the password: the argument is masked in the printed
//!   command line (mechanism: `Run` masks every argument equal to a secret).
//! - `MUST` skip with a printed line when `bundle/macos` holds no `.app`.
//! - `MUST NOT` write a zip or run a program when `<DryRun>` is true
//!   (mechanism: `Run` returns before `Command::Run::Fn`).
//! - `MUST` route `ditto`, `xcrun` and `spctl` through `Runtime::Command`
//!   (mechanism: `Run` calls `Command::Run::Fn`).
//!
//! ## Limits
//!
//! - Does not sign: the bundle must already carry the signature
//!   `Script::Sign` produced; notarization rejects an unsigned bundle.
//! - Does not wait for a submission that `notarytool` left pending: `--wait`
//!   makes `notarytool` block, and a status other than `Accepted` refuses.
//! - Does not read the notarization log automatically: the refusal names the
//!   submission id and the `xcrun notarytool log` command.
//! - Does not load an absent or unparsable configuration: it refuses because
//!   the notarization credentials are unknown.
//! - Does not read the API key contents: `key_path` names the `.p8` file and
//!   `notarytool` reads it; the path is resolved against the Mountain
//!   directory when relative and refused when absent.
//! - Does not mix the two authentication flows: when any of `key_path`,
//!   `key_id` or `issuer` is set, all three are required and the Apple-ID
//!   settings are ignored; the API key id and issuer are not secrets and are
//!   printed, while the Apple-ID password is still masked.
//!
//! Implementation detail: `Run`, `Find`, `Resolve`, `NonEmpty` and `Setting`
//! are the steps, used by `Fn` alone.

use std::{
	fs,
	path::{Path, PathBuf},
};

use crate::Runtime::{
	Command::{self, Output::Struct as Output},
	Error::{Enum, Result::Type},
};

/// Notarize and staple the built macOS bundle.
///
/// # Errors
///
/// Returns `Enum::Refused` when the host is not macOS, the notarization block
/// is absent or incomplete (Apple ID, team id and password variable, or key
/// path, key id and issuer), the password variable is unset, the API key file
/// is absent, no `.app` exists or `notarytool` does not accept the bundle,
/// `Enum::IO` when the bundle cannot be read, and `Enum::Command` when `ditto`,
/// `notarytool`, `stapler` or `spctl` cannot start or exits non-zero.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<()> {
	M!(Guard(
		cfg!(target_os = "macos"),
		Enum::Refused(String::from(
			"notarization is a macOS-only operation; run `Maintain Script \
			 Notarize` on macOS"
		))
	));

	let Mountain = LandRoot.join(Setting("MountainDir", "Element/Mountain"));

	let Level = Setting("BundleLevel", "debug");

	let Config = crate::Configuration::Load::Fn(
		&LandRoot.join(".vscode").join("land-config.json"),
	)
	.ok();

	let Settings = Config
		.as_ref()
		.and_then(|Each| Each.Binary.as_ref())
		.and_then(|Each| Each.Notarize.as_ref())
		.and_then(|Each| Each.MacOS.as_ref())
		.ok_or_else(|| {
			Enum::Refused(String::from(
				"binary.notarize.macos is not configured; set apple_id, \
				 password_env and team_id in .vscode/land-config.json",
			))
		})?;

	let KeyPath = NonEmpty(&Settings.KeyPath);

	let KeyID = NonEmpty(&Settings.KeyID);

	let Issuer = NonEmpty(&Settings.Issuer);

	let ApiKey = KeyPath.is_some() || KeyID.is_some() || Issuer.is_some();

	// The API-key flow uses all three fields together; the Apple-ID flow uses
	// the Apple ID, team id and password variable. A partial API-key block is
	// refused rather than silently falling back to Apple-ID authentication.
	let (Credentials, Secrets): (Vec<String>, Vec<String>) = if ApiKey {
		let KeyPath = KeyPath.ok_or_else(|| {
			Enum::Refused(String::from(
				"binary.notarize.macos.key_path is not set; API-key \
				 notarization needs the path of the App Store Connect .p8 key",
			))
		})?;

		let KeyID = KeyID.ok_or_else(|| {
			Enum::Refused(String::from(
				"binary.notarize.macos.key_id is not set; API-key \
				 notarization needs the App Store Connect API key identifier",
			))
		})?;

		let Issuer = Issuer.ok_or_else(|| {
			Enum::Refused(String::from(
				"binary.notarize.macos.issuer is not set; API-key \
				 notarization needs the App Store Connect API issuer identifier",
			))
		})?;

		let Resolved = Resolve(&Mountain, KeyPath);

		M!(Guard(
			Resolved.is_file(),
			Enum::Refused(format!(
				"binary.notarize.macos.key_path does not exist: {}",
				Resolved.display()
			))
		));

		(
			vec![
				"--key".to_string(),
				Resolved.display().to_string(),
				"--key-id".to_string(),
				KeyID.to_string(),
				"--issuer".to_string(),
				Issuer.to_string(),
			],
			Vec::new(),
		)
	} else {
		let AppleID = NonEmpty(&Settings.AppleID).ok_or_else(|| {
			Enum::Refused(String::from(
				"binary.notarize.macos.apple_id is not set; notarytool needs \
				 the Apple ID of the notarization account",
			))
		})?;

		let TeamID = NonEmpty(&Settings.TeamID).ok_or_else(|| {
			Enum::Refused(String::from(
				"binary.notarize.macos.team_id is not set; notarytool needs \
				 the team identifier",
			))
		})?;

		let PasswordEnvironmentVariable =
			NonEmpty(&Settings.PasswordEnvironmentVariable).ok_or_else(|| {
				Enum::Refused(String::from(
					"binary.notarize.macos.password_env is not set; name the \
					 environment variable that carries the Apple ID password",
				))
			})?;

		let Password = std::env::var(PasswordEnvironmentVariable)
			.ok()
			.filter(|Each| !Each.is_empty())
			.ok_or_else(|| {
				Enum::Refused(format!(
					"binary.notarize.macos.password_env names \
					 `{PasswordEnvironmentVariable}` but that environment \
					 variable is unset or empty"
				))
			})?;

		(
			vec![
				"--apple-id".to_string(),
				AppleID.to_string(),
				"--password".to_string(),
				Password.clone(),
				"--team-id".to_string(),
				TeamID.to_string(),
			],
			vec![Password],
		)
	};

	let Bundle = Mountain.join("Target").join(Level).join("bundle/macos");

	let App = M!(Take_Some_Or(Find(&Bundle)?, App, {
		println!("notarize\tskipped\tno .app in {}", Bundle.display());

		return Ok(());
	}));

	let Stem = App
		.file_stem()
		.and_then(|Each| Each.to_str())
		.unwrap_or("App");

	let Zip = Bundle.join(format!("{Stem}.zip"));

	Run(
		LandRoot,
		"ditto",
		&[
			"-c".to_string(),
			"-k".to_string(),
			"--keepParent".to_string(),
			"--sequesterRsrc".to_string(),
			App.display().to_string(),
			Zip.display().to_string(),
		],
		&[],
		DryRun,
	)?;

	let mut SubmitArgs:Vec<String> = vec![
		"notarytool".to_string(),
		"submit".to_string(),
		Zip.display().to_string(),
	];

	SubmitArgs.extend(Credentials);

	SubmitArgs.push("--wait".to_string());

	SubmitArgs.push("--output-format".to_string());

	SubmitArgs.push("json".to_string());

	let Submit = Run(
		LandRoot,
		"xcrun",
		&SubmitArgs,
		&Secrets,
		DryRun,
	)?;

	if !DryRun {
		let Value:serde_json::Value =
			serde_json::from_str(Submit.Stdout.trim()).map_err(|Cause| {
				Enum::Refused(format!(
					"notarytool output was not JSON: {Cause}; output: {}",
					Submit.Stdout.trim()
				))
			})?;

		let Status = Value
			.get("status")
			.and_then(|Each| Each.as_str())
			.unwrap_or("");

		if Status != "Accepted" {
			let Id = Value
				.get("id")
				.and_then(|Each| Each.as_str())
				.unwrap_or("?");

			let Message = Value
				.get("message")
				.and_then(|Each| Each.as_str())
				.unwrap_or("");

			return Err(Enum::Refused(format!(
				"notarytool did not accept the bundle: status `{Status}` id \
				 `{Id}` {Message}; run `xcrun notarytool log {Id}` for the log"
			)));
		}

		let Id = Value
			.get("id")
			.and_then(|Each| Each.as_str())
			.unwrap_or("?");

		println!("notarize\taccepted\t{Id}");
	}

	Run(
		LandRoot,
		"xcrun",
		&[
			"stapler".to_string(),
			"staple".to_string(),
			App.display().to_string(),
		],
		&[],
		DryRun,
	)?;

	Run(
		LandRoot,
		"xcrun",
		&[
			"stapler".to_string(),
			"validate".to_string(),
			App.display().to_string(),
		],
		&[],
		DryRun,
	)?;

	Run(
		LandRoot,
		"spctl",
		&[
			"--assess".to_string(),
			"--type".to_string(),
			"execute".to_string(),
			"--verbose".to_string(),
			App.display().to_string(),
		],
		&[],
		DryRun,
	)?;

	Ok(())
}

/// Find the first entry with an `app` extension directly inside one bundle
/// directory.
fn Find(Bundle:&Path) -> Type<Option<PathBuf>> {
	let Entries = match fs::read_dir(Bundle) {
		Ok(Entries) => Entries,

		Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => {
			return Ok(None);
		},

		Err(Cause) => return Err(Enum::IO(Cause)),
	};

	let mut Apps:Vec<PathBuf> = Vec::new();

	for Each in Entries {
		let Entry = Each.map_err(Enum::IO)?;

		let At = Entry.path();

		if At.extension().and_then(|Each| Each.to_str()) == Some("app") {
			Apps.push(At);
		}
	}

	Apps.sort();

	Ok(Apps.into_iter().next())
}

/// Resolve a configured path against the Mountain directory when relative.
fn Resolve(Mountain:&Path, Configured:&str) -> PathBuf {
	let Path = Path::new(Configured);

	match Path.is_absolute() {
		true => Path.to_path_buf(),

		false => Mountain.join(Path),
	}
}

/// Run one program through the command seam and return its captured output,
/// masking every secret argument in the printed command line and in dry runs.
fn Run(
	LandRoot:&Path,

	Program:&str,

	Args:&[String],

	Secrets:&[String],

	DryRun:bool,
) -> Type<Output> {
	let Borrowed:Vec<&str> = Args.iter().map(|Each| Each.as_str()).collect();

	let Printed:Vec<String> = Args
		.iter()
		.map(|Each| {
			match Secrets
				.iter()
				.any(|Secret| !Secret.is_empty() && Secret == Each)
			{
				true => String::from("***"),

				false => Each.clone(),
			}
		})
		.collect();

	println!("{}\t{}", Program, Printed.join(" "));

	match DryRun {
		true => {
			Ok(Output {
				Code:0,

				Stdout:String::new(),

				Stderr:String::new(),
			})
		},

		false => {
			let Done = Command::Run::Fn(Program, &Borrowed, LandRoot)?;

			match Done.Code {
				0 => Ok(Done),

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
	Value
		.as_deref()
		.map(|Each| Each.trim())
		.filter(|Each| !Each.is_empty())
}

/// One environment setting, or the shell's default.
fn Setting(Key:&str, Fallback:&str) -> String {
	match std::env::var(Key) {
		Ok(Value) if !Value.is_empty() => Value,

		_ => Fallback.to_string(),
	}
}
