//! # Script::Sign: sign the Tauri bundle with the Mountain entitlements
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>, <DryRun>) -> Type<()>`: checks the macOS host and
//!   `Entitlements.plist`, finds the `.app` in `bundle/macos`, copies the
//!   optional Air binary, strips extended attributes, re-signs with `codesign`
//!   and, when `CopyToDesktop` is set, copies the bundle to `~/Desktop`.
//! - `MUST` refuse a host that is not macOS (mechanism: the `cfg!(target_os =
//!   "macos")` guard in `Fn`).
//! - `MUST` refuse a missing or unparsable `Entitlements.plist` (mechanism:
//!   `Enum::Refused` in `Fn`).
//! - `MUST` skip with a printed line when `bundle/macos` holds no `.app`.
//! - `MUST NOT` copy, strip or sign when `<DryRun>` is true (mechanism: the
//!   `DryRun` checks in `Copy`, `CopyTree`, `Desktop`, `Executable` and `Run`).
//! - `MUST` route `xattr` and `codesign` through `Runtime::Command` (mechanism:
//!   `Run` calls `Command::Run::Fn`).
//!
//! ## Limits
//!
//! - Does not notarise: notarisation is the release pipeline's step.
//! - Does not report a desktop re-sign failure as an error: `Desktop` prints a
//!   warning and continues.
//! - Does not check that a `.app` entry is a directory.
//!
//! Implementation detail: `Desktop`, `Strip`, `Sign`, `Find`, `Copy`,
//! `CopyTree`, `CopyEach`, `Executable`, `Run` and `Setting` are the steps,
//! used by `Fn` alone.

use std::{
	fs,
	path::{Path, PathBuf},
};

use crate::Runtime::{
	Command,
	Error::{Enum, Result::Type},
};

/// Sign the Tauri bundle with the Mountain entitlements.
///
/// # Errors
///
/// Returns `Enum::Refused` when the host is not macOS or when
/// `Entitlements.plist` is missing or unparsable, `Enum::IO` when a copy,
/// strip or sign step cannot touch the filesystem, and `Enum::Command` when
/// `xattr` or `codesign` exits non-zero.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<()> {

	M!(Guard(
		cfg!(target_os = "macos"),

		Enum::Refused("signing is a macOS-only operation".to_string())
	));

	let Mountain = LandRoot.join(Setting("MountainDir", "Element/Mountain"));

	let Level = Setting("BundleLevel", "debug");

	let Entitlements = Mountain.join("Entitlements.plist");

	M!(Guard(
		Entitlements.is_file(),

		Enum::Refused(format!(
			"Entitlements.plist not found at {}",

			Entitlements.display()
		))
	));

	match plist::from_bytes::<plist::Value>(
		&fs::read(&Entitlements).map_err(Enum::IO)?,
	) {
		Ok(_) => {},

		Err(Cause) => {
			return Err(Enum::Refused(format!(
				"{} failed to parse: {}",

				Entitlements.display(),

				Cause
			)));
		},
	}

	let Bundle = Mountain.join("Target").join(&Level).join("bundle/macos");

	let App = M!(Take_Some_Or(Find(&Bundle)?, App, {
		println!("sign	skipped	no .app in {}", Bundle.display());

		return Ok(());
	}));

	let AppName = match App.file_name() {
		Some(Name) => Name.to_string_lossy().into_owned(),

		None => "App.app".to_string(),
	};

	// The Air binary carries the host executable suffix (`Air.exe` on Windows)
	// while the bundle resource keeps the same name the runtime resolves.
	let AirName = format!("Air{}", std::env::consts::EXE_SUFFIX);

	let Air = LandRoot.join("Element/Air/Target").join(&Level).join(&AirName);

	if Air.is_file() {
		println!("sign\tair\t{}", Air.display());

		let At = App.join("Contents/Resources").join(&AirName);

		Copy(&Air, &At, DryRun)?;

		Executable(&At, DryRun)?;
	} else {
		println!("sign\tair\tmissing {}", Air.display());
	}

	println!("sign\tsign\t{} ({})", AppName, Level);

	Strip(LandRoot, &App, DryRun)?;

	Sign(LandRoot, &Entitlements, &App, DryRun)?;

	if std::env::var("CopyToDesktop").is_ok() {
		Desktop(LandRoot, &Entitlements, &App, &AppName, DryRun)?;
	}

	Ok(())
}

/// The desktop copy the shell made when `CopyToDesktop` was set.
fn Desktop(
	LandRoot:&Path,

	Entitlements:&Path,

	App:&Path,

	AppName:&str,

	DryRun:bool,
) -> Type<()> {

	let At = PathBuf::from(M!(std::env::var("HOME") |> Default))
		.join("Desktop")
		.join(AppName);

	println!("sign\tdesktop\t{}", At.display());

	if !DryRun {
		match fs::remove_dir_all(&At) {
			Ok(()) => {},

			Err(Cause) => {
				if Cause.kind() != std::io::ErrorKind::NotFound {
					return Err(Enum::IO(Cause));
				}
			},
		}
	}

	CopyTree(App, &At, DryRun)?;

	Strip(LandRoot, &At, DryRun)?;

	match Sign(LandRoot, Entitlements, &At, DryRun) {
		Ok(()) => {},

		Err(_) => {
			println!("sign\tdesktop\twarning: re-sign failed");
		},
	}

	Ok(())
}

/// The `xattr -cr` step the shell ran before signing.
fn Strip(LandRoot:&Path, App:&Path, DryRun:bool) -> Type<()> {

	Run(
		LandRoot,

		"xattr",

		&["-cr".to_string(), App.display().to_string()],

		DryRun,
	)
}

/// The `codesign` step the shell ran.
fn Sign(
	LandRoot:&Path,

	Entitlements:&Path,

	App:&Path,

	DryRun:bool,
) -> Type<()> {

	Run(
		LandRoot,

		"codesign",

		&[
			"--force".to_string(),

			"--deep".to_string(),

			"--sign".to_string(),

			"-".to_string(),

			"--entitlements".to_string(),

			Entitlements.display().to_string(),

			App.display().to_string(),
		],

		DryRun,
	)
}

/// Find the first entry with an `app` extension directly inside one bundle
/// directory.
fn Find(Bundle:&Path) -> Type<Option<PathBuf>> {

	let Entries = Compositional::Recover! {
		Result: fs::read_dir(Bundle),

		Miss: return Ok(None),
	};

	let mut Apps:Vec<PathBuf> = Vec::new();

	for Each in Entries {
		let Entry = Each.map_err(Enum::IO)?;

		let At = Entry.path();

		if (At).extension().and_then(|Each| Each.to_str()) == Some("app") {
			Apps.push(At);
		}
	}

	Apps.sort();

	Ok(Apps.into_iter().next())
}

/// Copy one file, creating its parent directory.
fn Copy(From:&Path, To:&Path, DryRun:bool) -> Type<()> {

	println!("sign\tcopy\t{} -> {}", From.display(), To.display());

	match DryRun {
		true => Ok(()),

		false => {
			match To.parent() {
				Some(Parent) => {
					fs::create_dir_all(Parent)?;
				},

				None => {},
			}

			fs::copy(From, To).map(|_| ()).map_err(Enum::IO)
		},
	}
}

/// Copy one tree, creating every parent directory.
fn CopyTree(From:&Path, To:&Path, DryRun:bool) -> Type<()> {

	println!("sign\tcopy\t{} -> {}", From.display(), To.display());

	match DryRun {
		true => Ok(()),

		false => CopyEach(From, To),
	}
}

/// Copy one path, recursing when it is a directory.
fn CopyEach(From:&Path, To:&Path) -> Type<()> {

	if fs::metadata(From).map_err(Enum::IO)?.is_dir() {
		fs::create_dir_all(To)?;

		for Each in fs::read_dir(From).map_err(Enum::IO)? {
			let Entry = Each.map_err(Enum::IO)?;

			CopyEach(&Entry.path(), &To.join(Entry.file_name()))?;
		}

		return Ok(());
	}

	fs::copy(From, To).map(|_| ()).map_err(Enum::IO)
}

/// Mark one copied binary executable.
fn Executable(At:&Path, DryRun:bool) -> Type<()> {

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

/// One environment setting, or the shell's default.
fn Setting(Key:&str, Fallback:&str) -> String {

	match std::env::var(Key) {
		Ok(Value) if !Value.is_empty() => Value,

		_ => Fallback.to_string(),
	}
}
