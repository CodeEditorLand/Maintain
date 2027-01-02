//! # Provenance::Check::Test::Context_Digest_Tracks_Ledger_Certificate_And_Source_State: context digest tracks ledger, certificate and source state

#[test]
fn Fn() {
	let Temp = super::Temp::Struct::Create("context");

	let Root = &Temp.Root;

	std::fs::write(Root.join("Source.rs"), "// source\n")
		.expect("write source");

	std::fs::write(Root.join("Input.txt"), "input\n").expect("write input");

	std::fs::write(Root.join("Output.txt"), "output\n")
		.expect("write output");

	let Cert = Certificate::Fn(Root, "test/1");

	let Text =
		Hosted::Certificate::JSON(&Cert).expect("render certificate");

	std::fs::write(Root.join("Cert.json"), &Text)
		.expect("write certificate");

	let View = Ledger::Fn();

	let First = Context_Digest(Root, &View, None);

	assert_eq!(First, Context_Digest(Root, &View, None));

	// A changed certificate input row changes the certificate section root.
	std::fs::write(Root.join("Input.txt"), "changed\n")
		.expect("change input");

	assert_ne!(First, Context_Digest(Root, &View, None));

	std::fs::write(Root.join("Input.txt"), "input\n")
		.expect("restore input");

	assert_eq!(First, Context_Digest(Root, &View, None));

	// Certificate content changes the identity.
	let Other = Certificate::Fn(Root, "test/2");

	let Other_Text =
		Hosted::Certificate::JSON(&Other).expect("render other");

	std::fs::write(Root.join("Cert.json"), &Other_Text)
		.expect("write other");

	assert_ne!(First, Context_Digest(Root, &View, None));

	std::fs::write(Root.join("Cert.json"), &Text)
		.expect("restore certificate");

	assert_eq!(First, Context_Digest(Root, &View, None));

	// Source presence changes the identity.
	std::fs::remove_file(Root.join("Source.rs")).expect("remove source");

	assert_ne!(First, Context_Digest(Root, &View, None));

	std::fs::write(Root.join("Source.rs"), "// source\n")
		.expect("restore source");

	// Ledger metadata changes the identity.
	let mut Changed = Ledger::Fn();

	Changed.Generators[0].Gate = String::from("OtherGate");

	assert_ne!(First, Context_Digest(Root, &Changed, None));

	// Ledger declaration changes the identity.
	let mut Declared = Ledger::Fn();

	Declared.Generators[0].Inputs.push(String::from("Extra.txt"));

	assert_ne!(First, Context_Digest(Root, &Declared, None));
}

use crate::Provenance::Check::Context_Digest;

use super::{Certificate::Fn as Certificate, Ledger::Fn as Ledger};
