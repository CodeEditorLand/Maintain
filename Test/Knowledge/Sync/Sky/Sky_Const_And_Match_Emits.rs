//! # Test::Knowledge::Sync::Sky::Sky_Const_And_Match_Emits: The Rust emit reader resolves module `const` chains and `match` arms.

/// The Rust emit reader resolves module `const` chains and `match` arms.
#[test]
fn Fn() {
	let Emits = SkyChannel::Extract::Emit::Rust::Fn(
		concat!(
			"const WIRE: &str = \"sky://fixture/const\";\n",
			"const ALIAS: &str = WIRE;\n",
			"fn f(Kind: u8) {\n",
			"	let _ = handle.emit(ALIAS, payload);\n",
			"	let Name = match Kind {\n",
			"		0 => \"sky://fixture/a\",\n",
			"		_ => \"sky://fixture/b\",\n",
			"	};\n",
			"	let _ = handle.emit(Name, payload);\n",
			"}\n",
		),
		"Fixture.rs",
		&[],
	)
	.expect("the fixture parses");

	let Names:Vec<&str> = Emits.iter().map(|Each| Each.Name.as_str()).collect();

	assert_eq!(
		Names,
		vec!["sky://fixture/const", "sky://fixture/a", "sky://fixture/b"]
	);
}

use std::path::PathBuf;

use ::DeriveChannel::{Channel::{Extract, Extract::RouteTable}, Stub};
use ::DeriveHandler::{Handler};
use ::DeriveSkyChannel::{SkyChannel};
use ::Derive::{Define};
