//! # Provenance::Digest::Test::InputsPreservesDeclaredOrderAndMatchesInputRows: inputs preserves declared order and matches input rows

#[test]
fn Fn() {
	let Temp = Temp("inputs-rows");

	let Root = &Temp.Root;

	std::fs::create_dir_all(Root.join("Tree")).expect("create tree");

	std::fs::write(Root.join("Tree/One.txt"), "one\n").expect("write one");

	std::fs::write(Root.join("File.txt"), "file\n").expect("write file");

	let Declared = ["File.txt", "Tree", "Missing.txt", "SymbolicName"];

	let Rows = Inputs(Root, &Declared);

	assert_eq!(Rows.len(), Declared.len());

	assert!(Inputs(Root, &[]).is_empty());

	let Repeated = Inputs(Root, &["File.txt", "Tree", "File.txt"]);

	assert_eq!(Repeated.len(), 3);

	assert_eq!(Repeated[0], Repeated[2]);

	assert_eq!(Repeated[1], Input(Root, "Tree"));

	for (Row, Each) in Rows.iter().zip(Declared.iter()) {
		assert_eq!(*Row, Input(Root, *Each));
	}

	assert_eq!(
		Rows.iter().map(|Each| Each.Path.as_str()).collect::<Vec<&str>>(),
		vec!["File.txt", "Tree", "Missing.txt", "SymbolicName"]
	);

	let Parts: Vec<String> = Rows
		.iter()
		.map(|Each| {
			format!(
				"{}\t{}\t{}\t{}",
				Each.Path, Each.Kind, Each.SHA256, Each.Bytes
			)
		})
		.collect();

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	assert_eq!(
		Declared_Inputs_Digest(Root, &Declared),
		Hosted::Stage::Digest_Parts(&Refs)
	);
}

use super::Temp::Fn as Temp;

use crate::Provenance::Digest::Declared::{Input::Fn as Input, Inputs::Fn as Inputs, Inputs_Digest::Fn as Declared_Inputs_Digest};
