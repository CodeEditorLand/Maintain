//! # Script::Marker: clean the output cache when the profile changed
//!
//! ## What this is
//!
//! The profile marker: the comparison between the profile this run exported
//! and the one the last build wrote, the cache wipe that difference
//! implies, and the belt-and-braces check for an Electron build with no
//! desktop workbench on disk.
//!
//! ## Why it exists
//!
//! This module replaces the `ProfileMarker` shell helper, which the debug
//! and release builds sourced after they resolved `$PROFILE`. The shell
//! compared the new profile with the marker the last build wrote and wiped
//! the output cache when the two differed, so the next build regenerated
//! the right entry point instead of reusing the other workbench's. The
//! extra check is kept: an Electron build with no desktop workbench on disk
//! is a cache the next build cannot use.
//!
//! ## What it refuses
//!
//! - A write in a dry run: the flag prints every removal, creation and
//!   marker write, and touches nothing.
//! - A guessed profile: the current profile is the `PROFILE` the caller
//!   exported, which is what the shell required.
//! - A missing marker: an absent marker reads as an empty profile, so the
//!   first build cleans exactly once.
//!
//! Implementation detail: `Remove`, `Create` and `Write` are the three file
//! steps, used by `Fn` alone.

use std::{fs, path::Path};

use crate::Runtime::Error::{Enum, Result::Type};

/// Clean the output cache when the profile changed.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<()> {
	let Marker = LandRoot.join("Element/Output/Target/.LastProfile");

	let Last = match fs::read_to_string(&Marker) {
		Ok(Text) => Text.trim().to_string(),
		Err(_) => String::new(),
	};

	let Current = std::env::var("PROFILE").unwrap_or_default();

	if Last != Current {
		println!("marker\tprofile\t{} -> {}", Last, Current);

		Remove(&LandRoot.join("Element/Output/Configuration"), DryRun)?;
		Remove(
			&LandRoot.join("Element/Output/Target/Microsoft"),
			DryRun,
		)?;
		Create(&LandRoot.join("Element/Output/Target"), DryRun)?;
		Write(&Marker, &Current, DryRun)?;
	}

	let Electron = std::env::var("Electron")
		.map(|Each| Each == "true")
		.unwrap_or(false);

	if Electron {
		let Workbench = LandRoot.join(concat!(
			"Element/Output/Target/Microsoft/VSCode/vs/workbench/",
			"workbench.desktop.main.js",
		));

		if !Workbench.is_file() {
			println!("marker\telectron\tdesktop workbench missing");

			Remove(
				&LandRoot.join("Element/Output/Configuration"),
				DryRun,
			)?;
			Remove(
				&LandRoot.join("Element/Output/Target/Microsoft"),
				DryRun,
			)?;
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
				}

				None => {}
			}

			fs::write(At, Text).map_err(Enum::IO)
		}
	}
}
