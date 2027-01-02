//! # Provenance::Digest::Test::SessionRowsMatchCanonicalInputAndOutputRows: session rows match canonical input and output rows

#[test]
fn Fn() {
	let Temp = Temp("session-rows");

	let Root = &Temp.Root;

	std::fs::create_dir_all(Root.join("Tree")).expect("create tree");

	std::fs::write(Root.join("Tree/One.txt"), "one\n").expect("write one");

	std::fs::write(Root.join("File.txt"), "file\n").expect("write file");

	std::fs::write(Root.join("Output.txt"), "out\n").expect("write output");

	let Session = Session::New(Root, None);

	for Declared in ["File.txt", "Tree", "Missing.txt", "SymbolicName"] {
		assert_eq!(
			Session.Input(Declared),
			Input_With(Root, Declared, None)
		);
	}

	for Declared in ["Output.txt", "Tree", "Missing.txt"] {
		assert_eq!(
			Session.Output(Declared),
			Output_With(Root, Declared, None)
		);
	}

	assert_eq!(Session.Input("File.txt"), Session.Input("File.txt"));
}

use super::Temp::Fn as Temp;

use crate::Provenance::Digest::Declared::{Input_With::Fn as Input_With, Output_With::Fn as Output_With};
use crate::Provenance::Digest::Session::Struct as Session;
