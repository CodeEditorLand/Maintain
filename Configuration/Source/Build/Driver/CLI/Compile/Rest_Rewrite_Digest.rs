//! # Build::Driver::CLI::Compile::Rest_Rewrite_Digest: Digest of the Rest Rewrite program and polyfill sources: the Rest tree

/// Digest of the Rest Rewrite program and polyfill sources: the Rest tree
/// applies them to the VS Code tree (and the Rest binary embeds them), so the
/// tree marker keys on it and a Rewrite change rebuilds the tree instead of
/// reusing a stale `workbench.js`.
pub(crate) fn Fn(Root:&std::path::Path) -> String {
	let mut Hasher = std::collections::hash_map::DefaultHasher::new();

	let mut Paths:Vec<std::path::PathBuf> = Vec::new();

	Collect_Rewrite_Sources(
		&Root.join("Element/Rest/Configuration/Source/Rewrite"),
		&mut Paths,
	);

	// Hash the repository-relative, slash-normalised path: an absolute path
	// would make the marker differ per checkout root and per host separator.
	let mut Entries:Vec<(String, std::path::PathBuf)> = Paths
		.into_iter()
		.map(|Path| (Spatial::Path::Relative_Or::Fn(Root, &Path), Path))
		.collect();

	Entries.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	for (Relative, Path) in Entries {
		std::hash::Hash::hash(&Relative, &mut Hasher);

		if let Ok(Bytes) = std::fs::read(&Path) {
			std::hash::Hash::hash(&Bytes, &mut Hasher);
		}
	}

	format!("{:016x}", std::hash::Hasher::finish(&Hasher))
}

use std::{collections::HashMap, path::PathBuf};

use colored::Colorize;

use crate::{
	Build::Driver::CLI::{
		Compile::{
			Collect_Rewrite_Sources::Fn as Collect_Rewrite_Sources,
			Compile_Cocoon::Fn as Compile_Cocoon,
			Compile_Wind::Fn as Compile_Wind,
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
	Runtime::{
		Command::Stream,
		Error::{Enum, Result::Type},
	},
};
use self::Fn as Rest_Rewrite_Digest;
