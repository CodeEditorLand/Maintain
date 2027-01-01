//! # Script::Build::Marker: clean the output cache when the profile changed
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>, <DryRun>) -> Type<()>`: compares the `PROFILE` environment
//!   variable with `Element/Rest/Target/.LastProfile`, wipes
//!   `Element/Rest/Target/Microsoft`, recreates `Element/Rest/Target` and
//!   writes the new marker when they differ.
//! - `MUST` treat a missing or unreadable marker as an empty profile
//!   (mechanism: the `Err(_) => String::new()` arm in `Fn`).
//! - `MUST` also wipe `Element/Rest/Target/Microsoft` when `Electron` is truthy
//!   (`Hosted::Text::Truthy`) and the desktop workbench file is absent.
//! - `MUST NOT` touch anything when `<DryRun>` is true: every step prints and
//!   returns `Ok(())` (mechanism: the `match DryRun` in
//!   `Directory::Remove::Fn`, `Directory::Create::Fn` and
//!   `Directory::Write::Fn`).
//! - Refuses a filesystem failure as `Enum::IO` (mechanism: `map_err` in
//!   `Directory::Remove::Fn`, `Directory::Create::Fn` and
//!   `Directory::Write::Fn`).
//!
//! ## Limits
//!
//! - Does not validate `PROFILE`: any value is taken as the current profile.
//! - Does not delete the output cache for any reason other than a profile
//!   change or the Electron workbench check.
//!
//! Implementation detail: `Directory::Remove::Fn`, `Directory::Create::Fn` and
//! `Directory::Write::Fn` are the three file steps, used by `Fn` alone.

pub mod Directory;

/// Clean the output cache when the profile changed.
///
/// # Errors
///
/// Returns `Enum::IO` when a removal, creation or marker write fails.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> ErrorResultType<()> {

	let Marker = LandRoot.join("Element/Rest/Target/.LastProfile");

	let Last = match Hosted::Scan::File::Text(&Marker) {
		Ok(Text) => Text.trim().to_string(),

		Err(_) => String::new(),
	};

	let Current = M!(Hosted::Environment::Read::String("PROFILE") |> Default);

	if Last != Current {
		println!("marker	profile	{} -> {}", Last, Current);

		crate::Script::Build::Marker::Directory::Remove::Fn(
			&LandRoot.join("Element/Rest/Target/Microsoft"),

			DryRun,
		)?;

		crate::Script::Build::Marker::Directory::Create::Fn(
			&LandRoot.join("Element/Rest/Target"),

			DryRun,
		)?;

		crate::Script::Build::Marker::Directory::Write::Fn(
			&Marker, &Current, DryRun,
		)?;
	}

	if Hosted::Environment::Read::String("Electron")
		.is_some_and(|Each| Hosted::Text::Truthy::Fn(&Each))

	{
		if !LandRoot
			.join(concat!(
				"Element/Rest/Target/Microsoft/VSCode/out/vs/workbench/",

				"workbench.desktop.main.js",
			))
			.is_file()

		{
			println!("marker	electron	desktop workbench missing");

			crate::Script::Build::Marker::Directory::Remove::Fn(
				&LandRoot.join("Element/Rest/Target/Microsoft"),

				DryRun,
			)?;
		}
	}

	Ok(())
}

use std::path::Path;

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};
