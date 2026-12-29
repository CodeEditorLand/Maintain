//! # Build::Driver::CLI::Compile::Wind_IPC_Digest: Digest of Wind's compiled IPC tables: the Rest tree marker keys on it so a

/// Digest of Wind's compiled IPC tables: the Rest tree marker keys on it so a
/// channel-registry change rebuilds the tree.
pub(crate) fn Fn(Root:&std::path::Path) -> String {
	let mut Hasher = std::collections::hash_map::DefaultHasher::new();

	let IPC = Root.join("Element/Wind/Target/IPC");

	let mut Names:Vec<std::ffi::OsString> = std::fs::read_dir(&IPC)
		.map(|Each| {
			Each.filter_map(|Entry| Entry.ok().map(|E| E.file_name())).collect()
		})
		.unwrap_or_default();

	Names.sort();

	for Name in Names {
		if let Ok(Bytes) = std::fs::read(IPC.join(&Name)) {
			std::hash::Hash::hash(&Bytes, &mut Hasher);
		}
	}

	format!("{:016x}", std::hash::Hasher::finish(&Hasher))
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
