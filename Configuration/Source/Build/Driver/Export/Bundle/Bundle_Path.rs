//! # Build::Driver::Export::Bundle::Bundle_Path: The bundle path the `package` and `verify` hooks inspect: the server tree

/// The bundle path the `package` and `verify` hooks inspect: the server tree
/// for the `web-browser` profile, the host's Mountain bundle otherwise.
pub(crate) fn Fn(Context:&Context) -> PathBuf {

	let Level = Tier(Context);

	match Context.Profile == "web-browser" {
		true => Context.Root.join("Element/Rest/Target/Microsoft/VSCode"),

		false => {
			// The bundle artefact is host-specific: macOS writes a `.app`,
			// Windows an NSIS/MSI installer directory and Linux a deb/rpm/
			// appimage directory. A macOS-only path would refuse every
			// package step on the other hosts.
			let Bundles:&[&str] = match std::env::consts::OS {
				"macos" => &["bundle/macos/Mountain.app"],

				"windows" => &["bundle/nsis", "bundle/msi"],

				_ => &["bundle/deb", "bundle/rpm", "bundle/appimage"],
			};

			// `Mountain` is a member of the Land Cargo workspace, so a
			// workspace `tauri build` writes the bundle under `Land/Target`;
			// a standalone crate build writes under `Element/Mountain/Target`.
			// Accept whichever exists.
			let Candidates:Vec<PathBuf> = Bundles
				.iter()
				.flat_map(|Relative| {
					[
						Context.Root.join(format!(
							"Element/Mountain/Target/{Level}/{Relative}"
						)),
						Context.Root.join(format!("Target/{Level}/{Relative}")),
					]
				})
				.collect();

			match Candidates.iter().find(|Each| Each.exists()) {
				Some(Found) => Found.clone(),

				None => {
					Candidates
						.first()
						.cloned()
						.unwrap_or_else(|| Context.Root.join("Target"))
				},
			}
		},
	}
}

use std::{collections::HashMap, path::PathBuf};

use crate::Build::Driver::{
	Export::{
		Bundle::{
			Distribution_Configured::Fn as Distribution_Configured,
			Find_App::Fn as Find_App,
			Find_Files::Fn as Find_Files,
			NonEmpty::Fn as NonEmpty,
			Tier::Fn as Tier,
		},
		Contract::Context::Struct as Context,
		Distribution::{
			Updater_Manifest::Fn as Updater_Manifest,
			Verify_Command::Fn as Verify_Command,
			Verify_Distribution::Fn as Verify_Distribution,
		},
		Hook::{
			Build::Fn as Build,
			Compile::Fn as Compile,
			Derive::Fn as Derive,
			Package::Fn as Package,
			Resolve::Fn as Resolve,
			Settle::Fn as Settle,
			Stage::Fn as Stage,
			Verify::Fn as Verify,
		},
		Pipeline::{Handler_For::Fn as Handler_For, Run::Fn as Run},
		Store::{
			Absent::Fn as Absent,
			Locked::Fn as Locked,
			Refresh_Derived::Fn as Refresh_Derived,
			Refresh_Store::Fn as Refresh_Store,
			Retry::Fn as Retry,
		},
	},
	Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome},
};

use self::Fn as Bundle_Path;
