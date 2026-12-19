//! # Script::Marker: clean the output cache when the profile changed
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>, <DryRun>) -> Type<()>`: compares the `PROFILE` environment
//!   variable with `Element/Rest/Target/.LastProfile`, wipes
//!   `Element/Rest/Target/Microsoft`, recreates `Element/Rest/Target` and
//!   writes the new marker when they differ.
//! - `MUST` treat a missing or unreadable marker as an empty profile
//!   (mechanism: the `Err(_) => String::new()` arm in `Fn`).
//! - `MUST` also wipe `Element/Rest/Target/Microsoft` when `Electron` is `true`
//!   and the desktop workbench file is absent.
//! - `MUST NOT` touch anything when `<DryRun>` is true: every step prints and
//!   returns `Ok(())` (mechanism: the `match DryRun` in `Remove`, `Create` and
//!   `Write`).
//! - Refuses a filesystem failure as `Enum::IO` (mechanism: `map_err` in
//!   `Remove`, `Create` and `Write`).
//!
//! ## Limits
//!
//! - Does not validate `PROFILE`: any value is taken as the current profile.
//! - Does not delete the output cache for any reason other than a profile
//!   change or the Electron workbench check.
//!
//! Implementation detail: `Remove`, `Create` and `Write` are the three file
//! steps, used by `Fn` alone.

use std::{fs, path::Path};

use crate::Runtime::Error::{Enum, Result::Type};

/// Clean the output cache when the profile changed.
///
/// # Errors
///
/// Returns `Enum::IO` when a removal, creation or marker write fails.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<()> {
	let Marker = LandRoot.join("Element/Rest/Target/.LastProfile");

	let Last = match fs::read_to_string(&Marker) {
		Ok(Text) => Text.trim().to_string(),

		Err(_) => String::new(),
	};

	let Current = M!(std::env::var("PROFILE") |> Default);

	if Last != Current {
		println!("marker	profile	{} -> {}", Last, Current);

		Remove(&LandRoot.join("Element/Rest/Target/Microsoft"), DryRun)?;

		Create(&LandRoot.join("Element/Rest/Target"), DryRun)?;

		Write(&Marker, &Current, DryRun)?;
	}

	let Electron =
		std::env::var("Electron").map(|Each| Each == "true").unwrap_or(false);

	if Electron {
		let Workbench = LandRoot.join(concat!(
			"Element/Rest/Target/Microsoft/VSCode/out/vs/workbench/",
			"workbench.desktop.main.js",
		));

		if !Workbench.is_file() {
			println!("marker	electron	desktop workbench missing");

			Remove(&LandRoot.join("Element/Rest/Target/Microsoft"), DryRun)?;
		}
	}

	Ok(())
}

/// Remove one directory, when it is present.
fn Remove(At:&Path, DryRun:bool) -> Type<()> {
	if !At.exists() {
		return Ok(());
	}

	println!("marker\tremove\t{}", At.display());

	match DryRun {
		true => Ok(()),

		false => fs::remove_dir_all(At).map_err(Enum::IO),
	}
}

/// Create one directory, when it is absent.
fn Create(At:&Path, DryRun:bool) -> Type<()> {
	println!("marker\tcreate\t{}", At.display());

	match DryRun {
		true => Ok(()),

		false => fs::create_dir_all(At).map_err(Enum::IO),
	}
}

/// Write the profile marker.
fn Write(At:&Path, Text:&str, DryRun:bool) -> Type<()> {
	println!("marker\twrite\t{}", At.display());

	match DryRun {
		true => Ok(()),

		false => {
			match At.parent() {
				Some(Parent) => {
					fs::create_dir_all(Parent)?;
				},

				None => {},
			}

			fs::write(At, Text).map_err(Enum::IO)
		},
	}
}
