//=============================================================================//
// File Path: Element/Maintain/Source/Function/Script/Sign.rs
//=============================================================================//
// Module: Sign
//
// Brief Description: Sign the Tauri bundle with the Mountain entitlements.
//
// WHY THIS EXISTS:
// ================
//
// This module replaces `Land/Maintain/Script/SignBundle.sh`, the helper the
// debug and release builds ran after the Tauri bundle was produced. Tauri's
// ad-hoc signature does not bind the entitlements in `Entitlements.plist`,
// so Cocoon's V8 crashes and the file pickers never get a TCC prompt. The
// shell bundled the optional Air daemon, stripped extended attributes and
// re-signed the bundle with an ad-hoc identity. Those are file copies and
// two external programs, so the native form is the same sequence.
//
// Placeholder - macOS signing has no in-process replacement here. The
// `codesign` call below is the external step; it retires when the crate
// gains a native signing surface. Notarisation is the release pipeline's
// step, not this helper's.
//
// WHAT IT REFUSES:
// ================
//
// - A second spawn site: every program goes through `Function::Command`.
// - A signature without entitlements: a missing or unparsable plist is a
//   refusal, not a bundle signed with the wrong rights.
// - A write in a dry run: the flag prints every copy and every command, and
//   starts nothing.
//=============================================================================//

use std::{
	fs,
	path::{Path, PathBuf},
};

use crate::{
	Function::Command,
	Interface::Error::{Error, Result},
};

/// Sign the Tauri bundle with the Mountain entitlements.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Result<()> {
	if !cfg!(target_os = "macos") {
		return Err(Error::Refused(
			"signing is a macOS-only operation".to_string(),
		));
	}

	let Mountain =
		LandRoot.join(Setting("MountainDir", "Element/Mountain"));

	let Level = Setting("BundleLevel", "debug");

	let Entitlements = Mountain.join("Entitlements.plist");

	if !Entitlements.is_file() {
		return Err(Error::Refused(format!(
			"Entitlements.plist not found at {}",
			Entitlements.display()
		)));
	}

	let EntitlementsText = fs::read(&Entitlements).map_err(Error::Io)?;

	let _Parsed = match plist::from_bytes::<plist::Value>(&EntitlementsText)
	{
		Ok(Parsed) => Parsed,

		Err(Cause) => {
			return Err(Error::Refused(format!(
				"{} failed to parse: {}",
				Entitlements.display(),
				Cause
			)))
		}
	};

	let Bundle = Mountain
		.join("Target")
		.join(&Level)
		.join("bundle/macos");

	let App = match Find(&Bundle)? {
		Some(App) => App,

		None => {
			println!(
				"sign\tskipped\tno .app in {}",
				Bundle.display()
			);

			return Ok(());
		}
	};

	let AppName = match App.file_name() {
		Some(Name) => Name.to_string_lossy().into_owned(),

		None => "App.app".to_string(),
	};

	let Air = LandRoot
		.join("Element/Air/Target")
		.join(&Level)
		.join("Air");

	if Air.is_file() {
		println!("sign\tair\t{}", Air.display());

		let At = App.join("Contents/Resources/Air");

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
) -> Result<()> {
	let Home = std::env::var("HOME").unwrap_or_default();

	let At = PathBuf::from(Home).join("Desktop").join(AppName);

	println!("sign\tdesktop\t{}", At.display());

	if !DryRun {
		match fs::remove_dir_all(&At) {
			Ok(()) => {}

			Err(Cause) => {
				if Cause.kind() != std::io::ErrorKind::NotFound {
					return Err(Error::Io(Cause));
				}
			}
		}
	}

	CopyTree(App, &At, DryRun)?;

	Strip(LandRoot, &At, DryRun)?;

	match Sign(LandRoot, Entitlements, &At, DryRun) {
		Ok(()) => {}

		Err(_) => {
			println!("sign\tdesktop\twarning: re-sign failed");
		}
	}

	Ok(())
}

/// The `xattr -cr` step the shell ran before signing.
fn Strip(LandRoot:&Path, App:&Path, DryRun:bool) -> Result<()> {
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
) -> Result<()> {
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

/// Find the first `.app` directory directly inside one bundle directory.
fn Find(Bundle:&Path) -> Result<Option<PathBuf>> {
	let Entries = match fs::read_dir(Bundle) {
		Ok(Entries) => Entries,

		Err(_) => return Ok(None),
	};

	let mut Apps:Vec<PathBuf> = Vec::new();

	for Each in Entries {
		let Entry = Each.map_err(Error::Io)?;

		let At = Entry.path();

		if At.extension().and_then(|Each| Each.to_str()) == Some("app") {
			Apps.push(At);
		}
	}

	Apps.sort();

	Ok(Apps.into_iter().next())
}

/// Copy one file, creating its parent directory.
fn Copy(From:&Path, To:&Path, DryRun:bool) -> Result<()> {
	println!("sign\tcopy\t{} -> {}", From.display(), To.display());

	match DryRun {
		true => Ok(()),

		false => {
			match To.parent() {
				Some(Parent) => {
					fs::create_dir_all(Parent)?;
				}

				None => {}
			}

			fs::copy(From, To).map(|_| ()).map_err(Error::Io)
		}
	}
}

/// Copy one tree, creating every parent directory.
fn CopyTree(From:&Path, To:&Path, DryRun:bool) -> Result<()> {
	println!("sign\tcopy\t{} -> {}", From.display(), To.display());

	match DryRun {
		true => Ok(()),

		false => CopyEach(From, To),
	}
}

/// Copy one path, recursing when it is a directory.
fn CopyEach(From:&Path, To:&Path) -> Result<()> {
	let Meta = fs::metadata(From).map_err(Error::Io)?;

	if Meta.is_dir() {
		fs::create_dir_all(To)?;

		for Each in fs::read_dir(From).map_err(Error::Io)? {
			let Entry = Each.map_err(Error::Io)?;

			CopyEach(&Entry.path(), &To.join(Entry.file_name()))?;
		}

		return Ok(());
	}

	fs::copy(From, To).map(|_| ()).map_err(Error::Io)
}

/// Mark one copied binary executable.
fn Executable(At:&Path, DryRun:bool) -> Result<()> {
	println!("sign\texecutable\t{}", At.display());

	if DryRun {
		return Ok(());
	}

	#[cfg(unix)]
	{
		use std::os::unix::fs::PermissionsExt;

		let mut Permissions =
			fs::metadata(At).map_err(Error::Io)?.permissions();

		Permissions.set_mode(0o755);

		fs::set_permissions(At, Permissions).map_err(Error::Io)?;
	}

	Ok(())
}

/// Run one program through the command seam, or print it in a dry run.
fn Run(
	LandRoot:&Path,
	Program:&str,
	Args:&[String],
	DryRun:bool,
) -> Result<()> {
	let Borrowed:Vec<&str> =
		Args.iter().map(|Each| Each.as_str()).collect();

	println!("{}\t{}", Program, Borrowed.join(" "));

	match DryRun {
		true => Ok(()),

		false => {
			let Done = Command::Run(Program, &Borrowed, LandRoot)?;

			match Done.Code {
				0 => Ok(()),

				_ => Err(Error::Command(format!(
					"{}: {}",
					Program,
					Done.Stderr.trim()
				))),
			}
		}
	}
}

/// One environment setting, or the shell's default.
fn Setting(Key:&str, Fallback:&str) -> String {
	match std::env::var(Key) {
		Ok(Value) if !Value.is_empty() => Value,

		_ => Fallback.to_string(),
	}
}
