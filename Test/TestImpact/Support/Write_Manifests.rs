//! # Test::TestImpact::Support::Write_Manifests: Write every scratch Element and Substrate manifest used by impact selection.

/// Write every scratch Element and Substrate manifest used by impact selection.
pub(crate) fn Fn(Temp: &TestSupport::Scratch::Temp::Guard) {
	Scratch::Write::Fn(&Temp.Root, "Element/Maintain/Cargo.toml", MANIFEST);

	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Maintain/CodegenContract/Cargo.toml",
		"[package]\nname = \"CodegenContract\"\nversion = \"0.0.0\"\n",
	);

	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Maintain/Generator/Cargo.toml",
		"[package]\nname = \"Generator\"\nversion = \"0.0.0\"\n",
	);

	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Maintain/Scenario/Cargo.toml",
		"[package]\nname = \"Scenario\"\nversion = \"0.0.0\"\n",
	);

	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Common/Cargo.toml",
		"[package]\nname = \"Common\"\nversion = \"0.0.0\"\n",
	);

	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Mountain/Cargo.toml",
		"[package]\nname = \"Mountain\"\nversion = \"0.0.0\"\n",
	);

	Scratch::Write::Fn(
		&Temp.Root,
		"Substrate/Hosted/Cargo.toml",
		"[package]\nname = \"Hosted\"\nversion = \"0.0.0\"\n",
	);
}

use TestSupport::Scratch;

use crate::Support::Manifest::Const as MANIFEST;
