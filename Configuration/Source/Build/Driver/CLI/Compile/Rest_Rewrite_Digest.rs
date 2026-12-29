//! # Build::Driver::CLI::Compile::Rest_Rewrite_Digest: Digest of the Rest Rewrite program and polyfill sources: the Rest tree

/// Digest of the Rest build inputs that shape the Rest tree: every asset
/// under `Rewrite` (`.ts`/`.cts` programs, `.css` sheets, `.html`/`.md`
/// webview anchors and replacements) plus every `.rs` under
/// `Rest/Configuration/Source` (`Configure`, `Realize`, `Server/Product`,
/// `Modules`, ...), Rest's own `package.json` (dependency pins drive extension
/// placement and aliases) and the workspace `pnpm-workspace.yaml`
/// (`packageExtensions` declares the runtime-only placement edges). The Rest
/// tree is produced by the Rest binary, so both its embedded rewrite payloads
/// and the Rust stages that apply them must invalidate the reuse marker; a
/// stale marker previously reused an unflipped `editorOptions.js` after a
/// `Configure` fix.
pub(crate) fn Fn(Root:&std::path::Path) -> String {
	let mut Hasher = std::collections::hash_map::DefaultHasher::new();

	let mut Paths:Vec<std::path::PathBuf> = Vec::new();

	Collect_Rewrite_Sources(
		&Root.join("Element/Rest/Configuration/Source/Rewrite"),
		&mut Paths,
	);

	Collect_Rust_Sources(
		&Root.join("Element/Rest/Configuration/Source"),
		&mut Paths,
	);

	// Rest's manifest is a tree input: dependency pins decide what extension
	// package placement copies. The runtime-only placement edges come from the
	// workspace `pnpm-workspace.yaml` `packageExtensions`, so that file is the
	// second manifest input.
	let Manifest = Root.join("Element/Rest/package.json");

	if Manifest.is_file() {
		Paths.push(Manifest);
	}

	let Workspace = Root.join("pnpm-workspace.yaml");

	if Workspace.is_file() {
		Paths.push(Workspace);
	}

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

/// Collects every `.rs` source under `Dir` (the Rest compiler/configure
/// stages) so changes outside `Rewrite` invalidate the Rest tree marker.
fn Collect_Rust_Sources(
	Dir:&std::path::Path,

	Out:&mut Vec<std::path::PathBuf>,
) {
	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		if Path.is_dir() {
			Collect_Rust_Sources(&Path, Out);
		} else if Path.extension().and_then(|Extension| Extension.to_str())
			== Some("rs")
		{
			Out.push(Path);
		}
	}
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
use self::Fn as Rest_Rewrite_Digest;
