//! # CodegenProduct::Product::Merge::Fn: merge the `Product*` variables into `product.json`
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<Emit::Struct>`: read
//!   `product.json`, overlay the resolved `Product*` variables onto its parsed
//!   object, insert `extensionEnabledApiProposals` derived from the shipped
//!   built-in extension manifests, render tab-indented JSON and hand it to
//!   `Generator::Codegen::Engine::Emit::Write`, which compares and writes
//!   unless `DryRun`.
//! - `MUST` write only when the merged text differs and `DryRun` is false
//!   (mechanism: `Emit::Write` byte comparison and `DryRun` flag).
//! - `MUST` preserve every key the existing document holds when its text parses
//!   as a JSON object (mechanism: mutation of the parsed `Data`).
//! - `MUST` overwrite `extensionEnabledApiProposals` with the map derived from
//!   shipped built-in manifests on every run, so a grant cannot outlive its
//!   shipped extension or lag its declared proposals (mechanism:
//!   `Collect_Proposals::Collect` and the unconditional `Object::insert`).
//! - The merged document probes the shared `Hosted::Stage::Cache` through
//!   `Emit::Skip::Fn` with the canonical merged-document material, renderer
//!   identity and producer before rendering the JSON; a hit whose existing
//!   `product.json` still has its recorded SHA-256 skips rendering and writing,
//!   and a miss renders, writes through the one write stage and records the
//!   pre-render marker on a real run.
//! - Refuses an environment resolution or JSON serialisation failure
//!   (mechanism: `Enum::Refused` / `Enum::Manifest` via `Result`).
//!
//! ## Limits
//!
//! - Does not refuse a missing or malformed `product.json`: it starts from an
//!   empty object and a real run writes the merged defaults over it.
//! - Does not read through `Product::Read`, and does not validate the merged
//!   document against a schema.
//! - Single output stays on the shared `Emit::Skip::Fn`/`Emit::Write` path;
//!   merge, proposal collection and JSON rendering are intentionally serial
//!   (one artifact and one mutated document; no per-file fan-out).

/// Merge the `Product*` variables into `product.json`.
///
/// # Errors
///
/// Returns `Enum::Refused` when the environment cannot be resolved and
/// `Enum::Manifest` when rendering or writing fails.
pub fn Fn(
	LandRoot: &Path,

	DryRun: bool,
) -> ErrorResultType<Emit::Struct::EngineEmit> {
	let Values = super::super::Environment::Fn::Fn(LandRoot)?;

	let At = LandRoot
		.join(Common::Profile::Layout::Manifest::ProductManifest::Const);

	let mut Data = match std::fs::File::open(&At) {
		Ok(Handle) => {
			serde_json::from_reader::<_, serde_json::Value>(
				std::io::BufReader::new(Handle),
			)
			.unwrap_or_else(|_| serde_json::json!({}))
		},

		Err(_) => serde_json::json!({}),
	};

	if !Data.is_object() {
		Data = serde_json::json!({});
	}

	let Object = M!(Take_Some_Or(Data.as_object_mut(), Object, {
		return Err(RuntimeErrorEnum::Manifest(format!(
			"{}: not an object",
			At.display()
		)));
	}));

	let Short = super::Pick::Fn(&Values, "ProductNameShort", "FIDDEE");

	let Long = super::Pick::Fn(&Values, "ProductNameLong", "FIDDEE");

	// The five identity fields are DECLARED in `.env.Land` and were being
	// overwritten here by values derived from `ProductFlavor` - the tier
	// selection code, one letter per capability group. Two authorities, and the
	// derived one won: the declaration said `fiddee` and the bundle was named
	// `fiddee-IWTNMMMMMM`, with `.fiddee-IWTNMMMMMM` as the data folder, so a
	// user's settings would not survive a tier flip.
	//
	// A declaration that exists is the authority; this reads it. The defaults
	// below mirror `.env.Land` so an unset variable still yields a usable
	// identity rather than a name assembled from a build axis.
	Object.insert("nameShort".into(), serde_json::json!(Short));

	Object.insert("nameLong".into(), serde_json::json!(Long));

	Object.insert(
		"applicationName".into(),
		serde_json::json!(super::Pick::Fn(
			&Values,
			"ProductApplicationName",
			"fiddee"
		)),
	);

	Object.insert(
		"dataFolderName".into(),
		serde_json::json!(super::Pick::Fn(
			&Values,
			"ProductDataFolderName",
			".fiddee"
		)),
	);

	// `sharedDataFolderName` is required by the product interface and read by
	// `appSharedDataHome`; the descriptor had no field for it. It follows
	// `dataFolderName` unless a dedicated key declares one, so the two folder
	// names cannot drift into two authorities.
	Object.insert(
		"sharedDataFolderName".into(),
		serde_json::json!(super::Pick::Fn(
			&Values,
			"ProductSharedDataFolderName",
			super::Pick::Fn(&Values, "ProductDataFolderName", ".fiddee")
		)),
	);

	Object.insert(
		"urlProtocol".into(),
		serde_json::json!(super::Pick::Fn(
			&Values,
			"ProductURLProtocol",
			"fiddee"
		)),
	);

	Object.insert(
		"serverApplicationName".into(),
		serde_json::json!(super::Pick::Fn(
			&Values,
			"ProductServerApplicationName",
			"fiddee-server"
		)),
	);

	Object.insert(
		"embedderIdentifier".into(),
		serde_json::json!(super::Pick::Fn(
			&Values,
			"ProductEmbedderIdentifier",
			"fiddee-desktop"
		)),
	);

	Object.insert(
		"version".into(),
		serde_json::json!(super::Pick::Fn(
			&Values,
			"ProductVersion",
			"1.118.0"
		)),
	);

	Object.insert(
		"commit".into(),
		serde_json::json!(super::Pick::Fn(&Values, "ProductCommit", "dev")),
	);

	Object.insert(
		"quality".into(),
		serde_json::json!(super::Pick::Fn(
			&Values,
			"ProductQuality",
			"development"
		)),
	);

	// VS Code's proposed-API gate resolves an extension's usable proposals
	// from this map. It must list every shipped built-in that declares
	// `enabledApiProposals` (git's `workspaceFolderLocations`, npm's
	// `terminalQuickFixProvider`, the pinned `ms-vscode.js-debug`'s
	// `tunnels`, ...), otherwise the built-in activation throws `CANNOT use
	// API proposal`. Derive the grants from the upstream manifests minus
	// Rest's `BuiltIn` exclusion family, plus the marketplace built-ins
	// pinned by upstream `product.json` `builtInExtensions`, so excluded or
	// proprietary extensions are never granted and upstream proposal changes
	// arrive on the next codegen run.
	let Proposals = super::Collect_Proposals::Collect(LandRoot)?;

	Object.insert("extensionEnabledApiProposals".into(), Proposals);

	let Data_Bytes = serde_json::to_vec(&Data).map_err(|Each| {
		RuntimeErrorEnum::Refused(format!("product: {Each}"))
	})?;

	let Material =
		Emit::Skip::Digest_Material(&[&Hosted::Digest::Bytes::Fn(&Data_Bytes)]);

	let Emitted = Emit::Skip::Fn(
		LandRoot,
		&At,
		super::Constants::Producer::Const,
		"Codegen::Product::Merge::Render/1",
		&Material,
		DryRun,
		|| Ok(super::Render::Fn(&Data)?.into_bytes()),
	)?;

	println!(
		"product\t{}\t{}",
		At.display(),
		match Emitted.Changed {
			true => "changed",
			false => "unchanged",
		}
	);

	Ok(Emitted)
}

use std::{fs, path::Path};

use ::Generator::{
	Codegen::Engine::Emit,
	Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum},
};
