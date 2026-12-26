//! # Codegen::Product::Merge::Fn: merge the `Product*` variables into `product.json`
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<Emit::Struct>`: read
//!   `product.json`, overlay the resolved `Product*` variables onto its parsed
//!   object, render tab-indented JSON and hand it to
//!   `Codegen::Engine::Emit::Write`, which compares and writes unless `DryRun`.
//! - `MUST` write only when the merged text differs and `DryRun` is false
//!   (mechanism: `Emit::Write` byte comparison and `DryRun` flag).
//! - `MUST` preserve every key the existing document holds when its text parses
//!   as a JSON object (mechanism: mutation of the parsed `Data`).
//! - Refuses an environment resolution or JSON serialisation failure
//!   (mechanism: `Enum::Refused` / `Enum::Manifest` via `Result`).
//!
//! ## Limits
//!
//! - Does not refuse a missing or malformed `product.json`: it starts from an
//!   empty object and a real run writes the merged defaults over it.
//! - Does not read through `Product::Read`, and does not validate the merged
//!   document against a schema.

/// Merge the `Product*` variables into `product.json`.
///
/// # Errors
///
/// Returns `Enum::Refused` when the environment cannot be resolved and
/// `Enum::Manifest` when rendering or writing fails.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<Emit::Struct::Struct> {

	let Values = super::super::Environment::Fn::Fn(LandRoot)?;

	let At = LandRoot.join("Element/Sky/Public/product.json");

	let Current = M!(fs::read_to_string(&At) |> Default);

	let mut Data = M!(Take_Ok_Or(
		serde_json::from_str::<serde_json::Value>(&Current),

		Data,

		_,

		serde_json::json!({})
	));

	if !Data.is_object() {
		Data = serde_json::json!({});
	}

	let Object = M!(Take_Some_Or(Data.as_object_mut(), Object, {
		return Err(Enum::Manifest(format!("{}: not an object", At.display())));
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

			"ProductUrlProtocol",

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

	let Next = super::Render::Fn(&Data)?;

	let Emitted = Emit::Write::Fn(
		&At,

		&Next,

		super::Constants::Producer::Const,

		DryRun,

		None,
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

use crate::{
	Codegen::Engine::Emit,
	Runtime::Error::{Enum, Result::Type},
};
