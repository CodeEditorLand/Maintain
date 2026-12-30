//! # Build::Driver::CLI::Compile::Collect_Rewrite_Sources: Collects every source asset under `Dir` into `Out`.
//!
//! ## Contract
//!
//! - `Fn(Dir, Out) -> Result<(), String>`: recursively collects every file
//!   under `Dir` into `Out`. An unreadable directory, entry or file metadata
//!   is refused as `<path>: <error>` so the Rest tree digest can never be keyed
//!   on a partial rewrite asset set.
//!
//! ## Limits
//!
//! - Regular files only; directory entries are walked, not collected.

/// Collects every file under `Dir` into `Out`: the Rest rewrite tree embeds
/// `.ts` and `.cts` programs, `.css` sheets, `.html`/`.md` webview anchors and
/// replacements, so every one of them is an input to the compiled tree.
///
/// # Errors
///
/// Returns `<path>: <error>` when a directory cannot be read, an entry cannot
/// be enumerated or a path's metadata cannot be read.
pub(crate) fn Fn(
	Dir:&std::path::Path,

	Out:&mut Vec<std::path::PathBuf>,
) -> Result<(), String> {
	let Entries = std::fs::read_dir(Dir)
		.map_err(|Why| format!("{}: {Why}", Dir.display()))?;

	for Entry in Entries {
		let Entry = Entry
			.map_err(|Why| format!("{}: {Why}", Dir.display()))?;

		let Path = Entry.path();

		let Meta = std::fs::metadata(&Path)
			.map_err(|Why| format!("{}: {Why}", Path.display()))?;

		if Meta.is_dir() {
			Collect_Rewrite_Sources(&Path, Out)?;
		} else if Meta.is_file() {
			Out.push(Path);
		}
	}

	Ok(())
}

use std::{collections::HashMap, path::PathBuf};

use colored::Colorize;

use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Build::Driver::CLI::{
		Compile::{
			Compile_Cocoon::Fn as Compile_Cocoon,
			Compile_Wind::Fn as Compile_Wind,
			Rest_Rewrite_Digest::Fn as Rest_Rewrite_Digest,
			Wind_IPC_Digest::Fn as Wind_IPC_Digest,
		},
		Environment::{
			Featureless_Defaults::Fn as Featureless_Defaults,
			Prepare_Embedded_Frontend::Fn as Prepare_Embedded_Frontend,
			Publish_Environment::Fn as Publish_Environment,
			Relevant::Fn as Relevant,
			Web::Fn as Web,
		},
		Producer::Rest_Producer::Struct as Rest_Producer,
		Resolve::{
			Build::Fn as Build,
			Dispatch::Fn as Dispatch,
			Route_Profiles::Fn as Route_Profiles,
			Route_Show::Fn as Route_Show,
			VariantBuild::Fn as VariantBuild,
		},
		Size::{Dir_Bytes::Fn as Dir_Bytes, Size::Fn as Size},
		Stage::{
			Execute::Fn as Execute,
			Prepare::Fn as Prepare,
			Server::Fn as Server,
			Stage_Sidecar::Fn as Stage_Sidecar,
			TauriConfigOverride::Fn as TauriConfigOverride,
		},
	},
	CLI::Build::{Argument::Struct, Verb::Enum as Verb},
	Configuration,
	Configuration::Profile::Struct as Profile,
};
use ::Runtime::Command::Stream;
use self::Fn as Collect_Rewrite_Sources;
