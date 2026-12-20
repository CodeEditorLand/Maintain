//! # Script::Environment: resolve the tier environment and merge the product
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>, <DryRun>) -> Type<()>`: resolves the environment through
//!   `Codegen::Product::Environment`, prints the `Tier`, `Product` and
//!   `Network` sections, `CargoFeatures` and `CocoonEsbuildDefine`, then runs
//!   `Product::Merge::Fn`.
//! - `MUST` read the `.env.Land*` files through `Codegen::Product`, never
//!   through a second parser (mechanism: `Fn` calls
//!   `Product::Environment::Fn`).
//! - `MUST NOT` write when `<DryRun>` is true (mechanism: `<DryRun>` is passed
//!   to `Product::Merge::Fn`).
//! - `MUST` derive `CargoFeatures` from the twelve tier pairs plus
//!   `TierExtensionScan=Parallel` (mechanism: `Features`).
//! - Refuses an unreadable or unparsable environment (mechanism:
//!   `Enum::Refused` from `Product::Environment::Fn`) and a `define` that
//!   cannot be serialised (mechanism: `Enum::Manifest` in `Define`).
//!
//! ## Limits
//!
//! - Does not export a variable to the parent process: a child cannot change
//!   its parent's environment, so the resolved set is printed.
//! - Does not validate a tier value outside the twelve pairs; an unknown value
//!   contributes no feature.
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
///
/// # Errors
///
/// Returns `Enum::Refused` when the environment cannot be resolved,
/// `Enum::Manifest` when the `define` blob or the product merge cannot be
/// serialised, and `Enum::IO` when the product merge cannot write.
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
		let Token = M!(Take_Some_Or(Token(Key), Token, continue));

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
