//! # Build::Driver::Verify: the verification manifest the harness compares against
//!
//! ## Contract
//!
//! - `Fn(LandRoot, Profile, Row, Environment) -> Type<()>`: write
//!   `Target/Verify/Manifest.json` with the facts
//!   `Element/Water/Harness/Script/ App.mjs` compares (schema
//!   `Manifest.schema.json`): `Profile`, `Preset`, `Variant`, `Product`,
//!   `RouteBanner`, `DocumentMarker`, `Resources` (`Min`/`Required`),
//!   `Sidecars` and `Ipc.AllowNoop`.
//! - `MUST` derive every field from its owning registry: the Route row
//!   (`Build::Resolution::Route`), the product identity (`Codegen::Product::Read`), the
//!   host resolution (`Build::Resolution::Host::Resolve::Fn`) and the discard vocabulary
//!   (`IPC/Generated/DiscardVocabulary.json`, written by
//!   `Codegen::Sync::Vocabulary::Discard`) (mechanism: no literal field values in this
//!   module).
//! - `MUST` write atomically (tmp file + rename) and name the producer and the
//!   digest of the body in the document (mechanism: `Producer` and `Digest`).
//! - `MUST` create `Target/Verify` when absent (mechanism: `create_dir_all`).
//!
//! ## Limits
//!
//! - `Ipc.AllowNoop` carries the derived discard reasons (`<Family>:<Method>`);
//!   the harness matches them against the `done: <command>` names, so a reason
//!   only masks a failure when the two spellings coincide.
//! - `Resources.Required` lists the host resource destinations, not every file
//!   the bundle embeds.
//!
//! Because: the harness compared hand-copied expectations; the build already
//! knows the route, product, host resolution and discard vocabulary, so the
//! manifest is derived once and stored instead of re-declared in the script.

use std::{collections::HashMap, fs, path::Path};
use serde::Serialize;
use crate::{
	Build::Resolution::Route::Table::Route_Row::Struct as Route_Row,
	Runtime::Error::{Enum, Result::Type},
};

use crate::Build::Driver::Verify::Destination::Const as Destination;
use crate::Build::Driver::Verify::Producer::Const as Producer;
use crate::Build::Driver::Verify::Discard::Const as Discard;
use crate::Build::Driver::Verify::Resources::Struct as Resources_Row;
use crate::Build::Driver::Verify::Ipc::Struct as Ipc_Row;
use crate::Build::Driver::Verify::Body::Struct as Body_Row;
use crate::Build::Driver::Verify::Manifest::Struct as Manifest_Row;
use crate::Build::Driver::Verify::Allow_Noop::Fn as Allow_Noop;

/// Write the verification manifest for one build.
///
/// # Errors
///
/// Returns `Enum::IO` when the manifest cannot be written, `Enum::Manifest`
/// when `product.json` cannot be read, and `Enum::Refused` when the host
/// resolution fails.
pub fn Fn(
	LandRoot:&Path,

	Profile:&str,

	Row:&Route_Row,

	Environment:&HashMap<String, String>,
) -> Type<()> {
	let Preset = Row.Preset.as_str();

	let Variant = Row.Variant.as_str();

	let Document = crate::Codegen::Product::Read::Fn(LandRoot)?;

	let Product = Document
		.Data
		.get("nameShort")
		.and_then(serde_json::Value::as_str)
		.unwrap_or_default()
		.to_string();

	let RouteBanner = format!("Route={Preset}");

	let PresetRow = crate::Build::Resolution::Route::Preset::Preset_Row::Fn(LandRoot, Preset)?;

	let Sidecars =
		match PresetRow.as_ref().map(|Each| Each.ExtensionHost.as_str()) {
			Some("CocoonNode") => "node",

			_ => "none",
		};

	let mut Merged:bbtree::unsync::BBTreeMap<String, String> =
		Default::default();

	let _ = Merged.insert(
		String::from("TierSchemeAssets"),
		Environment
			.get("TierSchemeAssets")
			.cloned()
			.unwrap_or_else(|| String::from("Embedded")),
	);

	let _ = Merged.insert(
		String::from("Variant"),
		Environment
			.get("Variant")
			.cloned()
			.unwrap_or_else(|| Variant.to_string()),
	);

	let _ = Merged.insert(
		String::from("Product"),
		Environment.get("Product").cloned().unwrap_or_else(|| Row.Rest.clone()),
	);

	let _ = Merged.insert(
		String::from("LandPreset"),
		Environment
			.get("LandPreset")
			.cloned()
			.unwrap_or_else(|| Preset.to_string()),
	);

	let BinaryName = Compositional::Environment::Manifest::Binary_Name::Fn(
		&LandRoot.join("Element/Mountain/Cargo.toml"),
	)
	.unwrap_or_else(|| String::from("Mountain"));

	let WorkbenchRoute = crate::Build::Resolution::Host::Workbench_Route::Fn(&BinaryName);

	let Resolution = crate::Build::Resolution::Host::Resolve::Fn(&Merged, &WorkbenchRoute)?;

	let mut Required:Vec<String> =
		Resolution.Resources.into_iter().map(|(_, To)| To).collect();

	Required.sort();

	Required.dedup();

	let AllowNoop = Allow_Noop(LandRoot)?;

	let Body = Body_Row {
		Producer,

		Profile,

		Preset,

		Variant,

		Product:&Product,

		RouteBanner,

		DocumentMarker:&Product,

		Resources:Resources_Row { Min:Required.len(), Required:&Required },

		Sidecars,

		Ipc:Ipc_Row { AllowNoop:&AllowNoop },
	};

	let Raw =
		Tabular::Record::JSON::Encode::Tabbed::Fn(&Body).map_err(|Cause| Enum::Manifest(Cause))?;

	let Final = Manifest_Row { Body, Digest:Projective::File::Digest_Of::Fn(&Raw) };

	let Text =
		Tabular::Record::JSON::Encode::Tabbed::Fn(&Final).map_err(|Cause| Enum::Manifest(Cause))?;

	let At = LandRoot.join(Destination);

	if let Some(Parent) = At.parent() {
		fs::create_dir_all(Parent)?;
	}

	let Tmp = At.with_extension("json.tmp");

	fs::write(&Tmp, Text.as_bytes())?;

	fs::rename(&Tmp, &At)?;

	Ok(())
}

pub mod Destination;
pub mod Producer;
pub mod Discard;
pub mod Resources;
pub mod Ipc;
pub mod Body;
pub mod Manifest;
pub mod Allow_Noop;
