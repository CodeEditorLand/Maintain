//! # Build::Package::Tests::Support::Source::Fixture: build a scratch fixture with typed source and canonical manifest

/// Build a scratch fixture with typed source and canonical manifest.
pub(crate) fn Fn(Name: &str) -> (Temp, Package_Source, Package_Manifest) {
	let Temp = Temp::New(Name);

	Temp.Write("app/Mountain.exe", b"mountain-executable-fixture");

	Temp.Write("app/node.exe", b"node-executable-fixture");

	Temp.Write(
		"app/out/vs/workbench/workbench.js",
		b"console.log('workbench');\n",
	);

	Temp.Write("app/node_modules/native/index.js", b"module.exports = 1;\n");

	Temp.Write(
		"app/out/vs/workbench/fixtures/üm laut汉语/汉语.txt",
		"汉语\n".as_bytes(),
	);

	let Input_Facts = Facts(&Temp);

	let Plan =
		crate::Build::Resolution::Plan::Fn::Fn(&Root(), "debug-bundled", &[])
			.expect("debug-bundled plan");

	let Manifest =
		Emit::Build_Manifest::Fn(&Input_Facts, &Plan, "2026-12-28T18:00:00+02:00")
			.expect("build manifest");

	(Temp, Input_Facts, Manifest)
}

use crate::Build::Package::{Emit, Schema::{Package_Manifest, Package_Source}};
use crate::Build::Package::Tests::Support::Scratch::Root::Fn as Root;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Source::Facts::Fn as Facts;
