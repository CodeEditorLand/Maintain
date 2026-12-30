//! # Build::Driver::CLI::Compile::Wind_IPC_Digest: Digest of Wind's compiled IPC tables: the Rest tree marker keys on it so a
//!
//! ## Contract
//!
//! - `Fn(Root) -> Result<String, String>`: FNV-1a 64-bit lowercase hex digest
//!   over the sorted forward-slashed relative paths and bytes of every file
//!   below `Element/Wind/Target/IPC` recursively (nested channel/event tables
//!   included).
//! - `MUST` propagate an unreadable directory, entry or file as `Err`, and
//!   refuse an absent or empty IPC output directory, so the Rest tree marker
//!   can never be keyed on a partial or missing IPC table set.

/// Digest of Wind's compiled IPC tables: the Rest tree marker keys on it so a
/// channel-registry change rebuilds the tree.
pub(crate) fn Fn(Root:&std::path::Path) -> Result<String, String> {
	let IPC = Root.join("Element/Wind/Target/IPC");

	let mut Paths:Vec<std::path::PathBuf> = Vec::new();

	super::Collect_Rewrite_Sources::Fn(&IPC, &mut Paths)?;

	if Paths.is_empty() {
		return Err(format!(
			"wind IPC output directory is empty: {}",
			IPC.display()
		));
	}

	let mut Entries:Vec<(String, std::path::PathBuf)> = Paths
		.into_iter()
		.map(|Path| -> Result<(String, std::path::PathBuf), String> {
			let Relative = Hosted::Path::Relative::Fn(&IPC, &Path)
				.ok_or_else(|| {
					format!(
						"relative path {}: prefix not found",
						Path.display()
					)
				})?;

			Ok((Relative, Path))
		})
		.collect::<Result<Vec<(String, std::path::PathBuf)>, String>>()?;

	Entries.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	Entries.dedup_by(|Left, Right| Left.0 == Right.0);

	let mut Stream = Hosted::Digest::Fnv64::Struct::New();

	Stream.Update(b"land.wind-ipc/1\n");

	for (Relative, Path) in Entries {
		let Length = std::fs::metadata(&Path)
			.map_err(|Why| format!("{}: {Why}", Path.display()))?
			.len();

		Stream.Update(Relative.as_bytes());

		Stream.Update(&[0u8]);

		Stream.Update(&Length.to_be_bytes());

		Hosted::Digest::Fnv64::Read_Into(&Path, &mut Stream)
			.map_err(|Why| format!("{}: {Why}", Path.display()))?;
	}

	Ok(Hosted::Digest::Fnv64::Format(Stream.Finish()))
}

use std::path::PathBuf;

use colored::Colorize;
use ::Generator::Runtime::Error::{Enum, Result::Type};
use ::Runtime::Command::Stream;

use crate::{
	Build::Driver::CLI::{
		Compile::{
			Collect_Rewrite_Sources::Fn as Collect_Rewrite_Sources,
			Compile_Cocoon::Fn as Compile_Cocoon,
			Compile_Wind::Fn as Compile_Wind,
			Rest_Rewrite_Digest::Fn as Rest_Rewrite_Digest,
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
use self::Fn as Wind_IPC_Digest;
