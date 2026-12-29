//! # Build::Resolution::Host::Tauri_Environment: the host keys one Tauri build resolves
//!
//! ## Contract
//!
//! - `Fn(LandRoot, Environment) -> Type<BBTreeMap<String, String>>`: resolve
//!   the four keys `Build::Resolution::Host::Resolve` reads
//!   (`TierSchemeAssets`, `Variant`, `Product`, `LandPreset`) from the caller
//!   environment with the product-environment fallback the Tauri
//!   configuration override uses: a caller value wins, otherwise the key comes
//!   from `Codegen::Product::Environment::WithProduction` for the release
//!   answer `Build::Resolution::Profile_Descriptor::Environment_Is_Release`
//!   gives, and `TierSchemeAssets` defaults to `Embedded` while the other keys
//!   default to empty.
//! - `MUST` be the one merge for every consumer that resolves the Tauri host
//!   (`Build::Driver::CLI::Stage::TauriConfigOverride::Fn`,
//!   `Build::Package::Source::Derive` and `Build::Driver::Verify::Fn`), so the
//!   Tauri `--config` override, the package resource map and the verification
//!   manifest cannot disagree.
//!
//! ## Limits
//!
//! - Reads the product environment files only; does not resolve the host
//!   adapter, the resource map or the frontend directory itself.

/// Resolve the four host keys from the caller environment and the product
/// environment fallback.
///
/// # Errors
///
/// Returns `Enum::Refused` when the product environment files cannot be read
/// or parsed or need shell expansion.
pub fn Fn(
	LandRoot:&Path,

	Environment:&HashMap<String, String>,
) -> Type<BBTreeMap<String, String>> {
	let Release =
		crate::Build::Resolution::Profile_Descriptor::Environment_Is_Release(
			Environment,
		);

	let Resolved =
		crate::Codegen::Product::Environment::WithProduction::Fn(
			LandRoot, Release,
		)?;

	let Pick = |Key:&str, Default:&str| -> String {
		Environment
			.get(Key)
			.cloned()
			.or_else(|| Resolved.get(Key).cloned())
			.unwrap_or_else(|| Default.to_string())
	};

	let mut Merged:BBTreeMap<String, String> = Default::default();

	let _ = Merged.insert(
		String::from("TierSchemeAssets"),
		Pick("TierSchemeAssets", "Embedded"),
	);

	let _ = Merged.insert(String::from("Variant"), Pick("Variant", ""));

	let _ = Merged.insert(String::from("Product"), Pick("Product", ""));

	let _ = Merged.insert(
		String::from("LandPreset"),
		Pick("LandPreset", ""),
	);

	Ok(Merged)
}

use std::{collections::HashMap, path::Path};

use bbtree::unsync::BBTreeMap;

use crate::Runtime::Error::Result::Type;
