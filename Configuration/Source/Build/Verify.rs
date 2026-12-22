//! # Build::Verify: the verification manifest the harness compares against
//!
//! ## Contract
//!
//! - `Fn(LandRoot, Profile, Row, Environment) -> Type<()>`: write
//!   `Target/Verify/Manifest.json` with the facts `Element/Water/Harness/Script/
//!   App.mjs` compares (schema `Manifest.schema.json`): `Profile`, `Preset`,
//!   `Variant`, `Product`, `RouteBanner`, `DocumentMarker`, `Resources`
//!   (`Min`/`Required`), `Sidecars` and `Ipc.AllowNoop`.
//! - `MUST` derive every field from its owning registry: the Route row
//!   (`Build::Route`), the product identity (`Codegen::Product::Read`), the host
//!   resolution (`Build::Host::Resolve`) and the discard vocabulary
//!   (`IPC/Generated/DiscardVocabulary.json`, written by `Codegen::Sync::Discard`)
//!   (mechanism: no literal field values in this module).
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

use std::{
	collections::HashMap,
	fs,
	path::Path,
};

use serde::Serialize;

use crate::{
	Build::Route::Route_Row,
	Runtime::Error::{Enum, Result::Type},
};

/// The verification manifest, relative to the Land root.
const Destination:&str = "Target/Verify/Manifest.json";

/// The generator address the manifest names.
const Producer:&str = "Element/Maintain/Configuration/Source/Build/Verify.rs";

/// The generated discard vocabulary, relative to the Land root.
const Discard:&str =
	"Element/Mountain/Configuration/Source/IPC/Generated/DiscardVocabulary.json";

/// Resource expectations for the crawled graph.
#[derive(Debug, Serialize)]
struct Resources<'a> {
	/// Minimum number of crawled resource nodes.
	Min:usize,

	/// URL substrings that must appear in the crawled graph.
	Required:&'a [String],
}

/// IPC expectations for the harness activity check.
#[derive(Debug, Serialize)]
struct Ipc<'a> {
	/// DEV:IPC done names allowed to log `ok=false`.
	AllowNoop:&'a [String],
}

/// The verification manifest body (everything the digest covers).
#[derive(Debug, Serialize)]
struct Body<'a> {
	/// The generator that wrote this file.
	Producer:&'static str,

	/// The resolved profile name.
	Profile:&'a str,

	/// The Route preset the profile resolved to.
	Preset:&'a str,

	/// The shell variant of the Route row.
	Variant:&'a str,

	/// The product identity (`nameShort`).
	Product:&'a str,

	/// The route banner the app log must carry.
	RouteBanner:String,

	/// The token expected in the document title or app log.
	DocumentMarker:&'a str,

	/// Resource expectations.
	Resources:Resources<'a>,

	/// The expected sidecar mode (`none` or `node`).
	Sidecars:&'static str,

	/// IPC expectations.
	Ipc:Ipc<'a>,
}

/// The verification manifest document.
#[derive(Debug, Serialize)]
struct Manifest<'a> {
	/// The manifest body.
	#[serde(flatten)]
	Body:Body<'a>,

	/// The digest of the serialised body.
	Digest:String,
}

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

	let PresetRow = crate::Build::Route::Preset_Row(LandRoot, Preset)?;

	let Sidecars = match PresetRow
		.as_ref()
		.map(|Each| Each.ExtensionHost.as_str())
	{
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
		Environment
			.get("Product")
			.cloned()
			.unwrap_or_else(|| Row.Rest.clone()),
	);

	let _ = Merged.insert(
		String::from("LandPreset"),
		Environment
			.get("LandPreset")
			.cloned()
			.unwrap_or_else(|| Preset.to_string()),
	);

	let BinaryName = Compositional::Environment::Binary_Name(
		&LandRoot.join("Element/Mountain/Cargo.toml"),
	)
	.unwrap_or_else(|| String::from("Mountain"));

	let WorkbenchRoute = crate::Build::Host::Workbench_Route(&BinaryName);

	let Resolution = crate::Build::Host::Resolve(&Merged, &WorkbenchRoute)?;

	let mut Required:Vec<String> = Resolution
		.Resources
		.into_iter()
		.map(|(_, To)| To)
		.collect();

	Required.sort();

	Required.dedup();

	let Min = Required.len();

	let AllowNoop = Allow_Noop(LandRoot)?;

	let Body = Manifest {
		Producer,

		Profile,

		Preset,

		Variant,

		Product:&Product,

		RouteBanner,

		DocumentMarker:&Product,

		Resources:Resources { Min, Required:&Required },

		Sidecars,

		Ipc:Ipc { AllowNoop:&AllowNoop },

		Digest:String::new(),
	};

	let Raw = Tabular::JSON::Tabbed(&Body)
		.map_err(|Cause| Enum::Manifest(Cause))?;

	let Digest = Projective::File::Digest_Of(&Raw);

	let Final = Manifest {
		Digest:Digest.clone(),

		..Body
	};

	let Text = Tabular::JSON::Tabbed(&Final)
		.map_err(|Cause| Enum::Manifest(Cause))?;

	let At = LandRoot.join(Destination);

	if let Some(Parent) = At.parent() {
		fs::create_dir_all(Parent).map_err(|Cause| {
			Enum::IO(format!("{}: {Cause}", Parent.display()))
		})?;
	}

	let Tmp = At.with_extension("json.tmp");

	fs::write(&Tmp, Text.as_bytes())
		.map_err(|Cause| Enum::IO(format!("{}: {Cause}", Tmp.display())))?;

	fs::rename(&Tmp, &At)
		.map_err(|Cause| Enum::IO(format!("{}: {Cause}", At.display())))?;

	Ok(())
}

/// The discard reasons the derived vocabulary names, sorted.
fn Allow_Noop(LandRoot:&Path) -> Type<Vec<String>> {
	let At = LandRoot.join(Discard);

	let Text = match fs::read_to_string(&At) {
		Ok(Text) => Text,

		Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => {
			return Ok(Vec::new());
		},

		Err(Cause) => {
			return Err(Enum::IO(format!("{}: {Cause}", At.display())));
		},
	};

	let Data:serde_json::Value = serde_json::from_str(&Text)
		.map_err(|Cause| Enum::Manifest(format!("{}: {Cause}", At.display())))?;

	let mut Reasons:Vec<String> = Data
		.get("Reasons")
		.and_then(serde_json::Value::as_array)
		.map(|Rows| {
			Rows.iter()
				.filter_map(|Each| {
					Each.get("Reason")
						.and_then(serde_json::Value::as_str)
						.map(String::from)
				})
				.collect()
		})
		.unwrap_or_default();

	Reasons.sort();

	Reasons.dedup();

	Ok(Reasons)
}
