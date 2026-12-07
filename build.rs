#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments
)]

#[derive(Deserialize)]
struct Manifest {
	package:Package,
}

#[derive(Deserialize)]
struct Package {
	version:String,
}

fn main() {
	println!("cargo:rerun-if-changed=Cargo.toml");

	// The schema artifact is compiled in by `Policy::Schema::POLICY`, so a
	// changed artifact or a changed policy type has to rebuild the crate.
	println!("cargo:rerun-if-changed=Schema/Policy.schema.json");

	println!("cargo:rerun-if-changed=Source/Policy.rs");

	println!("cargo:rerun-if-changed=Source/Policy");

	println!(
		"cargo:rustc-env=CARGO_PKG_VERSION={}",
		toml::from_str::<Manifest>(
			&std::fs::read_to_string("Cargo.toml").expect("Cannot Cargo.toml.")
		)
		.expect("Cannot toml.")
		.package
		.version
	);

	// An artifact that does not parse would ship a schema no editor can read,
	// so the build refuses it here instead of at the consumer.
	serde_json::from_str::<serde_json::Value>(
		&std::fs::read_to_string("Schema/Policy.schema.json")
			.expect("Cannot Schema/Policy.schema.json."),
	)
	.expect("Cannot json.");
}

use serde::Deserialize;
