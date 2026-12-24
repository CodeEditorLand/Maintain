//! # Build::Driver::CLI::Compile::Rest_Rewrite_Digest: Digest of the Rest Rewrite program and polyfill sources: the Rest tree

use std::{collections::HashMap, path::PathBuf};
use colored::Colorize;
use crate::{
	CLI::Build::{Argument::Struct, Verb::Enum as Verb},
	Configuration,
	Configuration::Profile::Struct as Profile,
	Runtime::{
		Command::Stream,
		Error::{Enum, Result::Type},
	},
};

use self::Fn as Rest_Rewrite_Digest;
use crate::Build::Driver::CLI::Resolve::VariantBuild::Fn as VariantBuild;
use crate::Build::Driver::CLI::Resolve::Dispatch::Fn as Dispatch;
use crate::Build::Driver::CLI::Resolve::Build::Fn as Build;
use crate::Build::Driver::CLI::Size::Size::Fn as Size;
use crate::Build::Driver::CLI::Size::Dir_Bytes::Fn as Dir_Bytes;
use crate::Build::Driver::CLI::Environment::Relevant::Fn as Relevant;
use crate::Build::Driver::CLI::Environment::Featureless_Defaults::Fn as Featureless_Defaults;
use crate::Build::Driver::CLI::Environment::Publish_Environment::Fn as Publish_Environment;
use crate::Build::Driver::CLI::Environment::Prepare_Embedded_Frontend::Fn as Prepare_Embedded_Frontend;
use crate::Build::Driver::CLI::Environment::Web::Fn as Web;
use crate::Build::Driver::CLI::Stage::Server::Fn as Server;
use crate::Build::Driver::CLI::Stage::Prepare::Fn as Prepare;
use crate::Build::Driver::CLI::Compile::Compile_Cocoon::Fn as Compile_Cocoon;
use crate::Build::Driver::CLI::Compile::Compile_Wind::Fn as Compile_Wind;
use crate::Build::Driver::CLI::Compile::Collect_Rewrite_Sources::Fn as Collect_Rewrite_Sources;
use crate::Build::Driver::CLI::Compile::Wind_IPC_Digest::Fn as Wind_IPC_Digest;
use crate::Build::Driver::CLI::Producer::Rest_Producer::Struct as Rest_Producer;
use crate::Build::Driver::CLI::Stage::Execute::Fn as Execute;
use crate::Build::Driver::CLI::Stage::Stage_Sidecar::Fn as Stage_Sidecar;
use crate::Build::Driver::CLI::Stage::TauriConfigOverride::Fn as TauriConfigOverride;
use crate::Build::Driver::CLI::Resolve::Route_Profiles::Fn as Route_Profiles;
use crate::Build::Driver::CLI::Resolve::Route_Show::Fn as Route_Show;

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
