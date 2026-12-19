//! # Maintain::Build: the build script as adapter
//!
//! ## What this is
//!
//! Watches what the identity hashes, asks `Identity::Capture` for the record
//! and prints two lines — the console projection and the machine-readable
//! envelope; the derivation lives in `Source/Identity/`, compiled here by
//! `#[path]` so one body of code serves both build script and library.
//!
//! ## What it refuses
//!
//! - Nothing at this level: capture errors propagate and fail the build.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[macro_use]
#[path = "Source/Lexeme.rs"]
mod Template;

#[path = "Source/Identity/Context.rs"]
mod Identity;

use Connective::Build::Build;

fn main() -> Result<(), Box<dyn std::error::Error>> {
	let mut Directives = Build::New();

	// The schema artifact is compiled in by `Policy::Schema::Embedded`, so a
	// changed artifact or a changed policy type has to rebuild the crate.
	Directives.Watch("Schema/Policy.schema.json");
	Directives.Watch("Configuration/Source/Policy.rs");
	Directives.Watch("Configuration/Source/Policy");
	Directives.Watch("Cargo.toml");

	// The package this script runs in is the adapter's own knowledge: the
	// derivation takes it as an argument and never asks the process where it
	// is.
	let Package = std::env::current_dir()?;

	let Inventory = Identity::Inventory::Fn(&Package).map_err(|Each| {
		format!("the build inventory cannot be read: {Each:?}")
	})?;

	let (Identity, _Evidence) =
		Identity::Capture::Fn(&Inventory, |Name| std::env::var(Name).ok())
			.map_err(|Each| {
				format!("the build identity cannot be captured: {Each:?}")
			})?;

	// The directive list and the hashed input list are one list: every line
	// below is one entry of the inventory the capture just read, so a path
	// cannot be hashed without being watched.
	let DirectiveText =
		Identity::Inventory::Directive::Fn(&Inventory).join("\n");

	let InventoryDirectives = Build::Parse(&DirectiveText)?;

	Directives.Merge(&InventoryDirectives);

	let Build = Identity::Fingerprint::Fn(&Identity);

	let Version = Identity::Render::Fn(
		Identity::Render::Projection::Enum::Version,
		&Identity,
		&Build,
	);

	let JSON = Identity::Render::Fn(
		Identity::Render::Projection::Enum::JSON,
		&Identity,
		&Build,
	);

	Directives.Set("LAND_BUILD_IDENTITY", &Version);
	Directives.Set("LAND_BUILD_IDENTITY_JSON", &JSON);
	Directives.Warn(&format!("build identity {Build}"));

	// An artifact that does not parse would ship a schema no editor can read,
	// so the build refuses it here instead of at the consumer.
	serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(
		"Schema/Policy.schema.json",
	)?)?;

	// The package version stays Cargo's. It is read here only so a manifest
	// that states no version is refused at build time rather than at release
	// time.
	let Package_Manifest:toml::Value =
		toml::from_str(&std::fs::read_to_string("Cargo.toml")?)?;

	Package_Manifest
		.get("package")
		.and_then(|Each| Each.get("version"))
		.and_then(|Each| Each.as_str())
		.ok_or("Cargo.toml has no package.version")?;

	Directives.Emit()?;

	Ok(())
}
