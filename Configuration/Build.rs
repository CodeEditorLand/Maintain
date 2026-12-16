#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments
)]

//! The build script: an adapter, not a derivation engine.
//!
//! It watches what the identity hashes, asks `Identity::Capture` for the
//! record, and prints two lines - the console projection and the
//! machine-readable envelope. The derivation lives in `Source/Identity/`,
//! compiled here by `#[path]` so one body of code serves both the build script
//! and the library.

#[macro_use]
#[path = "Source/Lexeme.rs"]
mod Template;

#[path = "Source/Identity/Context.rs"]
mod Identity;

use serde::Deserialize;

#[derive(Deserialize)]
struct Manifest {
	package:Package,
}

#[derive(Deserialize)]
struct Package {
	version:String,
}

fn main() {
	// The schema artifact is compiled in by `Policy::Schema::POLICY`, so a
	// changed artifact or a changed policy type has to rebuild the crate.
	println!("cargo:rerun-if-changed=Schema/Policy.schema.json");

	println!("cargo:rerun-if-changed=Configuration/Source/Policy.rs");

	println!("cargo:rerun-if-changed=Configuration/Source/Policy");

	println!("cargo:rerun-if-changed=Cargo.toml");

	// The package this script runs in is the adapter's own knowledge: the
	// derivation takes it as an argument and never asks the process where it
	// is.
	let Package =
		std::env::current_dir().expect("Cannot the package directory.");

	let Inventory = match Identity::Inventory::Fn(&Package) {
		Ok(Each) => Each,

		Err(Each) => panic!("the build inventory cannot be read: {Each:?}"),
	};

	let (Identity, _Evidence) = match Identity::Capture::Fn(
		&Inventory,
		|Name| std::env::var(Name).ok(),
	) {
		Ok(Each) => Each,

		Err(Each) => {
			panic!("the build identity cannot be captured: {Each:?}")
		},
	};

	// The directive list and the hashed input list are one list: every line
	// below is one entry of the inventory the capture just read, so a path
	// cannot be hashed without being watched.
	for Each in Identity::Inventory::Directive::Fn(&Inventory) {
		println!("{}", Each);
	}

	let Build = Identity::Fingerprint::Fn(&Identity);

	println!(
		"cargo:rustc-env=LAND_BUILD_IDENTITY={}",
		Identity::Render::Fn(
			Identity::Render::Projection::Enum::Version,
			&Identity,
			&Build
		)
	);

	println!(
		"cargo:rustc-env=LAND_BUILD_IDENTITY_JSON={}",
		Identity::Render::Fn(
			Identity::Render::Projection::Enum::Json,
			&Identity,
			&Build
		)
	);

	println!("cargo:warning=build identity {}", Build);

	// An artifact that does not parse would ship a schema no editor can read,
	// so the build refuses it here instead of at the consumer.
	serde_json::from_str::<serde_json::Value>(
		&std::fs::read_to_string("Schema/Policy.schema.json")
			.expect("Cannot Schema/Policy.schema.json."),
	)
	.expect("Cannot json.");

	// The package version stays Cargo's. It is read here only so a manifest
	// that states no version is refused at build time rather than at release
	// time.
	toml::from_str::<Manifest>(
		&std::fs::read_to_string("Cargo.toml").expect("Cannot Cargo.toml."),
	)
	.expect("Cannot toml.")
	.package
	.version;
}
