//! # Test::Substitute::Render::contract_renders_the_pilot_contract_from_the_editor_plan: Assert `contract` renders the `Editor` plan pilot as structs and operation

/// Assert `contract` renders the `Editor` plan pilot as structs and operation
/// doc comments with a matching digest.
#[test]
fn Fn() {

	let Root = std::env::temp_dir()
		.join(format!("maintain-substitute-contract-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("scratch directory");

	let Knowledge = Root.join("Knowledge.redb");

	let Text = r#"{"Schema":"Land.BehaviouralIR/0","Module":{"Type":[{"Name":"Position","Field":[{"Name":"lineNumber","Type":"U32"},{"Name":"column","Type":"U32"}],"Operation":[{"Name":"with"}]}]}}"#;

	Store::Build::Plan::Write(
		&Knowledge,

		&[Store::Build::Plan::Type {
			Derivation:String::from("test"),

			Digest:Projective::File::Digest_Of::Fn(Text),

			ID:String::from("Editor"),

			Revision:String::from("test"),

			Schema:String::from("Land.BehaviouralIR/0"),

			Text:String::from(Text),
		}],
	)
	.expect("writes the Editor plan");

	let mut Fixture = crate::Support::Context::Fn();

	Fixture.Knowledge = Knowledge.clone();

	Fixture.Root = Root.clone();

	let Handler = Substitute::Pipeline::Handler_For::Fn("contract")
		.expect("contract handler");

	let Outcome = Handler(&Fixture).expect("renders the pilot contract");

	assert_eq!(Outcome.Command, "Contract::Derive");

	assert_eq!(Outcome.Gate, "plan Editor present");

	let File = Root.join("Target/Substitute/Contract.rs");

	let Written =
		std::fs::read_to_string(&File).expect("writes the contract file");

	assert!(Written.contains("pub struct Position"));

	assert!(
		Written.contains("contract for terminalService@vs/terminal.ts"),

		"the contract names the service it belongs to"
	);

	assert!(Written.contains("// boundary schemas: 0"));

	assert!(Written.contains("pub lineNumber: u32"));

	assert!(Written.contains("pub column: u32"));

	assert!(Written.contains("/// operation Position::with"));

	assert_eq!(Outcome.Digest, Projective::File::Digest_Of::Fn(&Written));

	let _ = std::fs::remove_dir_all(&Root);
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;

use LibraryMaintain::Build::Driver::Substitute;
