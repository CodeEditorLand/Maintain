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

	println!("cargo:rerun-if-changed=Source/Policy.rs");

	println!("cargo:rerun-if-changed=Source/Policy");

	println!("cargo:rerun-if-changed=Cargo.toml");

	// The directive list and the hashed input list are one list. Every
	// directory below holds files the identity can hash; the repository state
	// it reads is watched below, through the resolved git directory.
	for Each in ["Source", "Test", "Schema", "examples", "Documentation"] {
		println!("cargo:rerun-if-changed={}", Each);
	}

	println!("cargo:rerun-if-env-changed=RUSTFLAGS");

	println!("cargo:rerun-if-env-changed=CARGO_ENCODED_RUSTFLAGS");

	// This package is a submodule, so its git directory lives outside it. HEAD
	// is a symbolic ref, so a commit moves the ref file rather than HEAD; a ref
	// may also be packed. Watching the directory covers all three, and the
	// index covers a staged change.
	match git2::Repository::discover(".") {
		Ok(Handle) => {
			let At = Handle.path();

			for Each in ["HEAD", "refs", "packed-refs", "index"] {
				println!("cargo:rerun-if-changed={}", At.join(Each).display());
			}
		},

		Err(_) => {},
	}

	let Identity = match Identity::Capture::Fn(|Name| std::env::var(Name).ok())
	{
		Ok(Each) => Each,

		Err(Each) => panic!("the build identity cannot be captured: {Each:?}"),
	};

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
