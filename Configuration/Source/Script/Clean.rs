//! # Script::Clean: wipe every generated artefact before a clean build
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>, <DryRun>) -> Type<()>`: when `Clean` is `true`, removes
//!   the generated TypeScript, JavaScript and compiled output trees, removes
//!   the stale bridge-shape files, recreates the Rust generated directories and
//!   bumps every `.proto` modification time.
//! - `MUST` do nothing and print a skip when `Clean` is not `true` (mechanism:
//!   the `Enabled` check in `Fn`).
//! - `MUST NOT` touch anything when `<DryRun>` is true: every step prints and
//!   returns `Ok(())` (mechanism: the `match DryRun` in `Remove`, `RemoveFile`,
//!   `Create` and `Touch`).
//! - `MUST` skip `.proto` files under `node_modules`, `Target`, `target`,
//!   `Documentation` and `Dependency` (mechanism: `Keep` as the walk's fence).
//! - `MUST` route a filesystem failure as `Enum::IO` (mechanism: `map_err` in
//!   each step).
//!
//! ## Limits
//!
//! - Does not wipe the Rust generated directories: they are recreated, not
//!   removed, because they hold a tracked `mod.rs`.
//! - Does not bump a `.proto` the walk could not enter, or one under an
//!   excluded directory.
//!
//! Implementation detail: `Types`, `Rust`, `Scripts` and `Output` are the
//! four path lists, and `Bridges`, `Protos`, `Keep`, `Remove`, `RemoveFile`,
//! `Create` and `Touch` are the steps, all used by `Fn` alone.

use std::{
	fs,
	path::{Component, Path, PathBuf},
};

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Walk::Entry::Struct as Entry,
};

/// The TypeScript generated trees the clean step removes.
const Types:[&str; 2] = [
	"Element/Wind/Source/Effect/Generated",

	"Element/Sky/Source/Function/Generated",
];

/// The Rust generated trees the clean step recreates.
const Rust:[&str; 3] = [
	"Element/Mountain/Configuration/Source/IPC/Generated",

	"Element/Air/Configuration/Source/Vine/Generated",

	"Element/Grove/Configuration/Source/Protocol/Generated",
];

/// The JavaScript codegen trees the clean step removes.
const Scripts:[&str; 1] = ["Element/Wind/Configuration/Codegen"];

/// The compiled VS Code and Sky trees the clean step removes.
const Output:[&str; 2] = [
	"Element/Rest/Target/Microsoft/VSCode",

	"Element/Sky/Target/Static/Application/vs",
];

/// Wipe every generated artefact before a clean build.
///
/// # Errors
///
/// Returns `Enum::IO` when a removal, creation or touch fails.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<()> {

	let Enabled =
		std::env::var("Clean").map(|Each| Each == "true").unwrap_or(false);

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
fn Bridges(Directory:&Path) -> Vec<PathBuf> {

	crate::Runtime::Walk::Fn(
		Directory,

		|_:&Entry| true,

		|Entry:&Entry| {
			Entry.File
				&& Entry
					.Name
					.to_string_lossy()
					.ends_with("BridgeShapeGenerated.ts")
		},
	)
	.Paths
}

/// Every `.proto` file the shell bumped, outside a vendor or build tree.
fn Protos(LandRoot:&Path) -> Vec<PathBuf> {

	crate::Runtime::Walk::Fn(
		&LandRoot.join("Element"),

		|Entry:&Entry| Keep(&Entry.Path, LandRoot),

		|Entry:&Entry| {
			Entry.File
				&& (Entry.Path).extension().and_then(|Each| Each.to_str())

					== Some("proto")
		},
	)
	.Paths
}

/// Whether the walk may enter one path.
fn Keep(At:&Path, LandRoot:&Path) -> bool {

	let Rest = Compositional::Recover! {
		Result: At.strip_prefix(LandRoot),

		Miss: return true,
	};

	let Parts:Vec<String> = Rest
		.components()
		.filter_map(|Each| {
			match Each {
				Component::Normal(Name) => {
					Some(Name.to_string_lossy().into_owned())
				},

				_ => None,
			}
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
fn Remove(At:&Path, DryRun:bool) -> Type<()> {

	if !At.is_dir() {
		return Ok(());
	}

	println!("clean\tremove\t{}", At.display());

	match DryRun {
		true => Ok(()),

		false => fs::remove_dir_all(At).map_err(Enum::IO),
	}
}

/// Remove one stale file.
fn RemoveFile(At:&Path, DryRun:bool) -> Type<()> {

	println!("clean\tremove\t{}", At.display());

	match DryRun {
		true => Ok(()),

		false => fs::remove_file(At).map_err(Enum::IO),
	}
}

/// Recreate one directory `tonic-prost` needs to exist.
fn Create(At:&Path, DryRun:bool) -> Type<()> {

	println!("clean\tcreate\t{}", At.display());

	match DryRun {
		true => Ok(()),

		false => fs::create_dir_all(At).map_err(Enum::IO),
	}
}

/// Bump one file's modification time.
fn Touch(At:&Path, DryRun:bool) -> Type<()> {

	println!("clean\ttouch\t{}", At.display());

	match DryRun {
		true => Ok(()),

		false => {
			let File = fs::OpenOptions::new()
				.write(true)
				.open(At)
				.map_err(Enum::IO)?;

			File.set_modified(std::time::SystemTime::now()).map_err(Enum::IO)
		},
	}
}
