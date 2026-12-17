//! # Script::Environment: resolve the tier environment and merge the product
//!
//! ## What this is
//!
//! The resolved tier environment printed in three sections, the Rust
//! features those tiers select, the Cocoon `define` blob they produce, and
//! the product merge that writes the result.
//!
//! ## Why it exists
//!
//! This module replaces the `TierEnvironment` shell helper, which every
//! build sourced before it ran. The shell snapshotted the caller's
//! variables, sourced `.env.Land` and its overlays, re-applied the
//! snapshot, derived `CargoFeatures` and the Cocoon `define` blob, and then
//! invoked the product merge. A child process cannot export a variable to
//! its parent, so the native form does what a verb can do: it resolves the
//! same set, prints it, and performs the one step that writes - the product
//! merge - through the module that owns it.
//!
//! ## What it refuses
//!
//! - A second environment reader: the `.env.Land*` parse lives in
//!   `Codegen::Product`, so this module and the product merge cannot disagree
//!   about a value.
//! - An exported variable: the verb prints the resolved set, because a child
//!   cannot change its parent's environment.
//! - A write in a dry run: the flag prints the set and the product plan, and
//!   touches nothing.
//!
//! Implementation detail: `Show`, `Features`, `Define` and `Token` are the
//! four renderers, used by `Fn` alone.

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use crate::{
	Codegen::Product,
	Runtime::Error::{Enum, Result::Type},
};

/// Resolve the tier environment and merge the product identity.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<()> {
	let Environment = Product::Environment::Fn(LandRoot)?;

	let Production = Product::Production::Fn();

	println!("environment\tproduction\t{}", Production);

	Show(&Environment, "Tier");

	Show(&Environment, "Product");

	Show(&Environment, "Network");

	let Features = Features(&Environment);

	println!("environment\tCargoFeatures\t{}", Features);

	let Define = Define(&Environment)?;

	println!("environment\tCocoonEsbuildDefine\t{}", Define);

	Product::Merge::Fn(LandRoot, DryRun)?;

	Ok(())
}

/// Print one prefix of the resolved environment, sorted by key.
fn Show(Environment:&BBTreeMap<String, String>, Prefix:&str) {
	for (Key, Value) in Environment {
		if Key.starts_with(Prefix) {
			println!("{}\t{}\t{}", Prefix.to_ascii_lowercase(), Key, Value);
		}
	}
}

/// The Rust features the resolved tiers select.
fn Features(Environment:&BBTreeMap<String, String>) -> String {
	let Pairs:[(&str, &str, &str); 12] = [
		(
			"TierRemoteProcedureCall",
			"SharedMemory",
			"TierRemoteProcedureCallSharedMemory",
		),
		("TierHTTPProxy", "Hyper", "TierHTTPProxyHyper"),
		("TierLogger", "Ring", "TierLoggerRing"),
		("TierFileSystem", "Layer4", "TierFileSystemLayer4"),
		("TierFindFiles", "Layer4", "TierFindFilesLayer4"),
		("TierGlob", "Native", "TierGlobNative"),
		("TierFileWatcher", "Layer4", "TierFileWatcherLayer4"),
		("TierSchemeAssets", "Hybrid", "TierSchemeAssetsHybrid"),
		("TierConfiguration", "Eager", "TierConfigurationEager"),
		("TierDiagnostics", "Delta", "TierDiagnosticsDelta"),
		("TierClipboard", "Layer4", "TierClipboardLayer4"),
		("TierOpenExternal", "Layer4", "TierOpenExternalLayer4"),
	];

	let mut Out:Vec<&str> = Vec::new();

	for (Key, Value, Feature) in Pairs {
		if M!(Environment |> Key(Key) |> Map(|Each| Each.as_str()))
			== Some(Value)
		{
			Out.push(Feature);
		}
	}

	if M!(Environment
		|> Key("TierExtensionScan")
		|> Map(|Each| Each.as_str()))
		== Some("Parallel")
	{
		Out.push("TierExtensionScanParallel");
	}

	Out.join(",")
}

/// The Cocoon `define` blob the resolved environment produces.
fn Define(Environment:&BBTreeMap<String, String>) -> Type<String> {
	let mut Out:serde_json::Map<String, serde_json::Value> =
		serde_json::Map::new();

	for (Key, Value) in Environment {
		let Token = match Token(Key) {
			Some(Token) => Token,

			None => continue,
		};

		let Quoted = serde_json::to_string(Value)
			.map_err(|Cause| Enum::Manifest(Cause.to_string()))?;

		Out.insert(Token, serde_json::Value::String(Quoted));
	}

	serde_json::to_string(&Out)
		.map_err(|Cause| Enum::Manifest(Cause.to_string()))
}

/// The `__Land<Section>_<Key>__` token one variable becomes.
fn Token(Key:&str) -> Option<String> {
	for (Source, Name) in
		[("Tier", "Tier"), ("Product", "Product"), ("Network", "Network")]
	{
		match Key.strip_prefix(Source) {
			Some(Rest) => {
				return Some(format!("__Land{}_{}__", Name, Rest));
			},

			None => {},
		}
	}

	None
}
