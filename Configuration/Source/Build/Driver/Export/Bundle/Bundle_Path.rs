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
use crate::Build::Driver::Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome};

use self::Fn as Bundle_Path;
use crate::Build::Driver::Export::Contract::Context::Struct as Context;
use crate::Build::Driver::Export::Hook::Resolve::Fn as Resolve;
use crate::Build::Driver::Export::Hook::Derive::Fn as Derive;
use crate::Build::Driver::Export::Hook::Compile::Fn as Compile;
use crate::Build::Driver::Export::Hook::Stage::Fn as Stage;
use crate::Build::Driver::Export::Hook::Build::Fn as Build;
use crate::Build::Driver::Export::Hook::Package::Fn as Package;
use crate::Build::Driver::Export::Bundle::NonEmpty::Fn as NonEmpty;
use crate::Build::Driver::Export::Bundle::Distribution_Configured::Fn as Distribution_Configured;
use crate::Build::Driver::Export::Bundle::Tier::Fn as Tier;
use crate::Build::Driver::Export::Bundle::Find_App::Fn as Find_App;
use crate::Build::Driver::Export::Bundle::Find_Files::Fn as Find_Files;
use crate::Build::Driver::Export::Distribution::Verify_Command::Fn as Verify_Command;
use crate::Build::Driver::Export::Distribution::Updater_Manifest::Fn as Updater_Manifest;
use crate::Build::Driver::Export::Distribution::Verify_Distribution::Fn as Verify_Distribution;
use crate::Build::Driver::Export::Store::Locked::Fn as Locked;
use crate::Build::Driver::Export::Store::Retry::Fn as Retry;
use crate::Build::Driver::Export::Store::Absent::Fn as Absent;
use crate::Build::Driver::Export::Store::Refresh_Derived::Fn as Refresh_Derived;
use crate::Build::Driver::Export::Store::Refresh_Store::Fn as Refresh_Store;
use crate::Build::Driver::Export::Hook::Verify::Fn as Verify;
use crate::Build::Driver::Export::Hook::Settle::Fn as Settle;
use crate::Build::Driver::Export::Pipeline::Handler_For::Fn as Handler_For;
use crate::Build::Driver::Export::Pipeline::Run::Fn as Run;
