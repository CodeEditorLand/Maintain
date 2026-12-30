//! # Build::Driver::CLI::Compile::Wind_IPC_Digest: Digest of Wind's compiled IPC tables: the Rest tree marker keys on it so a
//!
//! ## Contract
//!
//! - `Fn(Root) -> Result<String, String>`: FNV-1a 64-bit lowercase hex digest
//!   over the sorted names and bytes of every file in `Element/Wind/Target/IPC`.
//! - `MUST` propagate an unreadable directory, entry or file as `Err` so the
//!   Rest tree marker can never be keyed on a partial IPC table set.

/// Digest of Wind's compiled IPC tables: the Rest tree marker keys on it so a
/// channel-registry change rebuilds the tree.
pub(crate) fn Fn(Root:&std::path::Path) -> Result<String, String> {
	let IPC = Root.join("Element/Wind/Target/IPC");

	let Entries = std::fs::read_dir(&IPC)
		.map_err(|Why| format!("{}: {Why}", IPC.display()))?;

	let mut Names:Vec<std::ffi::OsString> = Vec::new();

	for Entry in Entries {
		let Entry = Entry
			.map_err(|Why| format!("{}: {Why}", IPC.display()))?;

		Names.push(Entry.file_name());
	}

	Names.sort();

	let mut Material:Vec<u8> = Vec::new();

	for Name in Names {
		let Path = IPC.join(&Name);

		let Bytes = std::fs::read(&Path)
			.map_err(|Why| format!("{}: {Why}", Path.display()))?;

		Material.extend_from_slice(Name.to_string_lossy().as_bytes());

		Material.push(0);

		Material.extend_from_slice(&(Bytes.len() as u64).to_be_bytes());

		Material.extend_from_slice(&Bytes);
	}

	Ok(Hosted::Digest::Fnv64::Fn(&Material))
}

use std::{collections::HashMap, path::PathBuf};

use colored::Colorize;

use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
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
use ::Runtime::Command::Stream;
use self::Fn as Wind_IPC_Digest;
