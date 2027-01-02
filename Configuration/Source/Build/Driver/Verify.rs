//! # Build::Driver::Verify: the verification manifest derived from the build's facts
//!
//! ## Contract
//!
//! - `Fn(LandRoot, Profile, Row, Environment) -> Type<()>`: write
//!   `Target/Verify/Manifest.json` (`Common::Profile::Layout::TestOutput::
//!   VerifyManifestFile`; `Element/Maintain/Test/Build/Verify.rs` checks the
//!   document against the owning registries) with the facts `Profile`,
//!   `Preset`, `Variant`, `Product`, `RouteBanner`, `DocumentMarker`,
//!   `Resources` (`Min`/`Required`), `Sidecars`, `IPC.AllowNoop` and the typed
//!   `BuildInfo` record.
//! - `MUST` derive every field from its owning registry: the Route row
//!   (`Build::Resolution::Route`), the typed build info
//!   (`CodegenIdentity::Identity::BuildInfo::Collect`), the host resolution
//!   (`Build::Resolution::Host::Resolve::Fn` over the four host keys from
//!   `Build::Resolution::Host::Tauri_Environment::Fn`, the same merge the Tauri
//!   configuration override and the package source read) and the discard
//!   vocabulary (`IPC/Generated/DiscardVocabulary.rs`, written by
//!   `CodegenSync::Sync::Vocabulary::Discard`) (mechanism: no literal field
//!   values in this module).
//! - `MUST` write atomically through `Hosted::File::Writes::WriteAtomic` (unique
//!   sibling temporary + rename) and name the producer and the digest of the
//!   body in the document (mechanism: `Producer` and `Digest`).
//! - `MUST` create `Target/Verify` when absent (mechanism:
//!   `Hosted::File::Writes::WriteAtomic` creates the parent directory).
//!
//! ## Limits
//!
//! - `IPC.AllowNoop` carries the derived discard reasons (`<Family>:<Method>`)
//!   from the generated discard vocabulary; no active verifier matches them
//!   against runtime `done: <command>` names.
//! - `Resources.Required` lists the host resource destinations, not every file
//!   the bundle embeds.
//!
//! Because: the build already knows the route, product, host resolution and
//! discard vocabulary, so the manifest is derived once from the owning
//! registries and stored instead of re-declared by hand.

/// Write the verification manifest for one build.
///
/// # Errors
///
/// Returns `Enum::IO` when the manifest cannot be written, `Enum::Manifest`
/// when `product.json` cannot be read, and `Enum::Refused` when the host
/// resolution fails.
pub fn Fn(
	LandRoot: &Path,

	Profile: &str,

	Row: &Route_Row,

	Environment: &BBTreeMap<String, String>,
) -> ErrorResultType<()> {
	let Preset = Row.Preset.as_str();

	let Document = ::CodegenProduct::Product::Read::Fn(LandRoot)?;

	let Build_Info =
		::CodegenIdentity::Identity::BuildInfo::Collect::From_Product(
			LandRoot,
			&Document.Data,
		)?;

	let Product = Build_Info.Product.clone();

	let RouteBanner = format!("Route={Preset}");

	let PresetRow = crate::Build::Resolution::Route::Preset::Preset_Row::Fn(
		LandRoot, Preset,
	)?;

	let Sidecars =
		match PresetRow.as_ref().map(|Each| Each.ExtensionHost.as_str()) {
			Some("CocoonNode") => "node",

			_ => "none",
		};

	let BinaryName = Compositional::Environment::Manifest::Binary_Name::Fn(
		&LandRoot.join("Element/Mountain/Cargo.toml"),
	)
	.unwrap_or_else(|| String::from("Mountain"));

	let WorkbenchRoute =
		crate::Build::Resolution::Host::Workbench_Route::Fn(&BinaryName);

	let Host_Environment =
		crate::Build::Resolution::Host::Tauri_Environment::Fn(
			LandRoot,
			Environment,
		)?;

	let Resolution = crate::Build::Resolution::Host::Resolve::Fn(
		&Host_Environment,
		&WorkbenchRoute,
	)?;

	let mut Required: Vec<String> =
		Resolution.Resources.into_iter().map(|(_, To)| To).collect();

	Required.sort();

	Required.dedup();

	let AllowNoop = Allow_Noop(LandRoot)?;

	let Body = Body_Row {
		Producer,

		Profile,

		Preset,

		Variant: Row.Variant.as_str(),

		Product: &Product,

		BuildInfo: &Build_Info,

		RouteBanner,

		DocumentMarker: &Product,

		Resources: Resources_Row { Min: Required.len(), Required: &Required },

		Sidecars,

		IPC: IPC_Row { AllowNoop: &AllowNoop },
	};

	let Raw = Tabular::Record::JSON::Encode::Tabbed::Fn(&Body)
		.map_err(|Cause| RuntimeErrorEnum::Manifest(Cause))?;

	Hosted::File::Writes::WriteAtomic::Fn(
		&LandRoot.join(Destination),
		&Tabular::Record::JSON::Encode::Tabbed::Fn(&Manifest_Row {
			Body,
			Digest: Projective::File::Digest_Of::Fn(&Raw),
		})
		.map_err(|Cause| RuntimeErrorEnum::Manifest(Cause))?,
	)
	.map_err(|Message| RuntimeErrorEnum::IO(std::io::Error::other(Message)))?;

	let _ = Hosted::Scan::Cache::Invalidate_Any(&LandRoot.join(Destination));

	Ok(())
}

pub mod Destination;

pub mod Producer;

pub mod Discard;

pub mod Resources;

pub mod IPC;

pub mod Body;

pub mod Manifest;

pub mod Allow_Noop;

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::Build::{
	Driver::Verify::{
		Allow_Noop::Fn as Allow_Noop,
		Body::VerifyBodyRow as Body_Row,
		Destination::Const as Destination,
		Discard::Const as Discard,
		IPC::VerifyIPC as IPC_Row,
		Manifest::VerifyManifestRow as Manifest_Row,
		Producer::Const as Producer,
		Resources::VerifyResources as Resources_Row,
	},
	Resolution::Route::Table::Route_Row::TableRoute_Row as Route_Row,
};
