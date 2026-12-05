//=============================================================================//
// File Path: Element/Maintain/Source/Function/Script/Clean.rs
//=============================================================================//
// Module: Clean
//
// Brief Description: Wipe every generated artefact before a clean build.
//
// WHY THIS EXISTS:
// ================
//
// This module replaces `Land/Maintain/Script/CleanGenerated.sh`, the helper
// a build sourced when `Clean=true`. The shell wiped the TypeScript
// generated trees, recovered the Rust generated directories `tonic-prost`
// needs to exist, bumped every `.proto` mtime so `cargo` reruns each
// `build.rs`, and wiped the Output and Sky trees that would otherwise keep
// last build's polyfilled bytes. Each of those is a file operation, so the
// native form is a list of paths and a walk, not a second shell.
//
// WHAT IT REFUSES:
// ================
//
// - A write when `Clean` is not `true`: the helper is a no-op, which is what
//   the shell did when the variable was unset.
// - A blind wipe of the Rust generated trees: they hold a tracked `mod.rs`,
//   so the shell only recreated them and bumped the protos instead.
// - A write in a dry run: the flag prints every removal, creation and
//   touch, and touches nothing.
//=============================================================================//

use std::{
	fs,
	path::{Component, Path, PathBuf},
};

use walkdir::WalkDir;

use crate::Interface::Error::{Error, Result};

/// The TypeScript generated trees the shell wiped.
const Types:[&str; 3] = [
	"Element/Wind/Source/Effect/Generated",
	"Element/Cocoon/Source/Generated",
	"Element/Sky/Source/Function/Generated",
];

/// The Rust generated trees the shell only recreated.
const Rust:[&str; 4] = [
	"Element/Mountain/Source/Vine/Generated",
	"Element/Mountain/Source/IPC/Generated",
	"Element/Air/Source/Vine/Generated",
	"Element/Grove/Source/Protocol/Generated",
];

/// The JavaScript codegen trees the shell wiped.
const Scripts:[&str; 2] = [
	"Element/Wind/Configuration/Codegen",
	"Element/Cocoon/Configuration/Codegen",
];

/// The Output and Sky trees the shell wiped.
const Output:[&str; 2] = [
	"Element/Output/Target",
	"Element/Sky/Target/Static/Application/vs",
];

/// Wipe every generated artefact before a clean build.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Result<()> {
	let Enabled = std::env::var("Clean")
		.map(|Each| Each == "true")
		.unwrap_or(false);

	if !Enabled {
		println!("clean\tskipped\tClean is not true");

		return Ok(());
	}

	for Each in Types {
		Remove(&LandRoot.join(Each), DryRun)?;
	}

	for Each in Bridges(&LandRoot.join("Element/Wind/Source/Effect")) {
		RemoveFile(&Each, DryRun)?;
	}

	for Each in Rust {
		Create(&LandRoot.join(Each), DryRun)?;
	}

	for Each in Protos(LandRoot) {
		Touch(&Each, DryRun)?;
	}

	for Each in Scripts {
		Remove(&LandRoot.join(Each), DryRun)?;
	}

	for Each in Output {
		Remove(&LandRoot.join(Each), DryRun)?;
	}

	Ok(())
}

/// The stale bridge-shape files the shell removed one by one.
fn Bridges(Dir:&Path) -> Vec<PathBuf> {
	let mut Out:Vec<PathBuf> = Vec::new();

	for Each in WalkDir::new(Dir) {
		let Entry = match Each {
			Ok(Entry) => Entry,
			Err(_) => continue,
		};

		if !Entry.file_type().is_file() {
			continue;
		}

		if Entry
			.file_name()
			.to_string_lossy()
			.ends_with("BridgeShapeGenerated.ts")
		{
			Out.push(Entry.path().to_path_buf());
		}
	}

	Out
}

/// Every `.proto` file the shell bumped, outside a vendor or build tree.
fn Protos(LandRoot:&Path) -> Vec<PathBuf> {
	let mut Out:Vec<PathBuf> = Vec::new();

	for Each in WalkDir::new(LandRoot.join("Element"))
		.into_iter()
		.filter_entry(|Entry| Keep(Entry.path(), LandRoot))
	{
		let Entry = match Each {
			Ok(Entry) => Entry,
			Err(_) => continue,
		};

		if !Entry.file_type().is_file() {
			continue;
		}

		if Entry.path().extension().and_then(|Each| Each.to_str())
			== Some("proto")
		{
			Out.push(Entry.path().to_path_buf());
		}
	}

	Out
}

/// Whether the walk may enter one path.
fn Keep(At:&Path, LandRoot:&Path) -> bool {
	let Rest = match At.strip_prefix(LandRoot) {
		Ok(Rest) => Rest,

		Err(_) => return true,
	};

	let Parts:Vec<String> = Rest
		.components()
		.filter_map(|Each| match Each {
			Component::Normal(Name) => {
				Some(Name.to_string_lossy().into_owned())
			}

			_ => None,
		})
		.collect();

	!Parts.iter().any(|Each| {
		matches!(
			Each.as_str(),
			"node_modules"
				| "Target"
				| "target"
				| "Documentation"
				| "Dependency"
		)
	})
}

/// Remove one directory, when it is present.
fn Remove(At:&Path, DryRun:bool) -> Result<()> {
	if !At.is_dir() {
		return Ok(());
	}

	println!("clean\tremove\t{}", At.display());

	match DryRun {
		true => Ok(()),

		false => fs::remove_dir_all(At).map_err(Error::Io),
	}
}

/// Remove one stale file.
fn RemoveFile(At:&Path, DryRun:bool) -> Result<()> {
	println!("clean\tremove\t{}", At.display());

	match DryRun {
		true => Ok(()),

		false => fs::remove_file(At).map_err(Error::Io),
	}
}

/// Recreate one directory `tonic-prost` needs to exist.
fn Create(At:&Path, DryRun:bool) -> Result<()> {
	println!("clean\tcreate\t{}", At.display());

	match DryRun {
		true => Ok(()),

		false => fs::create_dir_all(At).map_err(Error::Io),
	}
}

/// Bump one file's modification time.
fn Touch(At:&Path, DryRun:bool) -> Result<()> {
	println!("clean\ttouch\t{}", At.display());

	match DryRun {
		true => Ok(()),

		false => {
			let File = fs::OpenOptions::new()
				.write(true)
				.open(At)
				.map_err(Error::Io)?;

			File.set_modified(std::time::SystemTime::now())
				.map_err(Error::Io)
		}
	}
}
