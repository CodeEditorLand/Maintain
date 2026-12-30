//! # Build::Driver::CLI::Compile::Rest_Rewrite_Digest: Digest of the Rest Rewrite program and polyfill sources: the Rest tree
//!
//! ## Contract
//!
//! - `Fn(Root) -> Result<String, String>`: FNV-1a 64-bit lowercase hex digest
//!   over the sorted repository-relative paths and bytes of every Rest rewrite
//!   asset, every non-test `.rs` under `Rest/Configuration/Source` (collected
//!   through `Hosted::Cache::Collect_Sources`), Rest's `package.json` and the
//!   workspace `pnpm-workspace.yaml`.
//! - `MUST` propagate an unreadable directory, entry or file as `Err` so the
//!   Rest tree marker can never be keyed on a partial input set.

/// Digest of the Rest build inputs that shape the Rest tree: every asset
/// under `Rewrite` (`.ts`/`.cts` programs, `.css` sheets, `.html`/`.md`
/// webview anchors and replacements) plus every non-test `.rs` under
/// `Rest/Configuration/Source` (`Configure`, `Realize`, `Server/Product`,
/// `Modules`, ...), Rest's own `package.json` (dependency pins drive extension
/// placement and aliases) and the workspace `pnpm-workspace.yaml`
/// (`packageExtensions` declares the runtime-only placement edges). The Rest
/// tree is produced by the Rest binary, so both its embedded rewrite payloads
/// and the Rust stages that apply them must invalidate the reuse marker; a
/// stale marker previously reused an unflipped `editorOptions.js` after a
/// `Configure` fix.
pub(crate) fn Fn(Root:&std::path::Path) -> Result<String, String> {
	let mut Paths:Vec<std::path::PathBuf> = Vec::new();

	Collect_Rewrite_Sources(
		&Root.join("Element/Rest/Configuration/Source/Rewrite"),
		&mut Paths,
	)?;

	let mut Rust_Files:Vec<String> = Vec::new();

	Hosted::Cache::Collect_Sources::Fn(
		Root,
		&Root.join("Element/Rest/Configuration/Source"),
		&mut Rust_Files,
	)?;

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

	for Relative in Rust_Files {
		Entries.push((Relative.clone(), Root.join(&Relative)));
	}

	Entries.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	Entries.dedup_by(|Left, Right| Left.0 == Right.0);

	let mut Stream = Hosted::Digest::Fnv64::Struct::New();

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
use self::Fn as Rest_Rewrite_Digest;
