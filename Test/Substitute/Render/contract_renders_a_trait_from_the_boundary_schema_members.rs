//! # Test::Substitute::Render::contract_renders_a_trait_from_the_boundary_schema_members: Assert `contract` renders a trait from boundary schema members, omitting

/// Assert `contract` renders a trait from boundary schema members, omitting
/// private members, deduplicating overloads and resolving modifier names.
#[test]
fn Fn() {

	let Root = std::env::temp_dir()
		.join(format!("maintain-substitute-schema-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("scratch directory");

	let Knowledge = Root.join("Knowledge.redb");

	let Module = "vs/terminal.ts";

	let Key = format!("terminalService@{Module}");

	Store::Interface::Boundary::Write(
		&Knowledge,

		&[Store::Interface::Boundary::Type {
			Channels:Vec::new(),

			Holes:0,

			Proxies:Vec::new(),

			Schemas:vec![format!("{Module}#ITerminal")],

			Service:Key.clone(),
		}],
	)
	.expect("writes the boundary");

	Store::Contract::Schema::Write(
		&Knowledge,

		&[Store::Contract::Schema::Type {
			Derivation:String::from("test"),

			Extends:Vec::new(),

			Holes:Vec::new(),

			ID:format!("{Module}#ITerminal"),

			Kind:String::from("interface"),

			Line:Some(1),

			Members:vec![
				Store::Contract::Schema::Member {
					Name:String::from("get"),

					Kind:String::from("method"),

					Signature:String::from(
						"get(id: number): ITerminal | undefined",
					),
				},
				Store::Contract::Schema::Member {
					Name:String::from("get"),

					Kind:String::from("method"),

					Signature:String::from("get(): ITerminal[]"),
				},
				Store::Contract::Schema::Member {
					Name:String::from("onDidChange"),

					Kind:String::from("property"),

					Signature:String::from("onDidChange: Event<ITerminal>"),
				},
				Store::Contract::Schema::Member {
					Name:String::from("private"),

					Kind:String::from("method"),

					Signature:String::from(
						"private getLoggerEntry(id: string)",
					),
				},
				Store::Contract::Schema::Member {
					Name:String::from("async"),

					Kind:String::from("method"),

					Signature:String::from("async download(resource: URI)"),
				},
			],

			Module:String::from(Module),

			Name:String::from("ITerminal"),

			Side:String::from("both"),

			SourceSHA256:None,
		}],
	)
	.expect("writes the schema");

	let mut Fixture = crate::Support::Context::Fn();

	Fixture.Knowledge = Knowledge.clone();

	Fixture.Root = Root.clone();

	Fixture.Service = Key;

	let Handler = Substitute::Pipeline::Handler_For::Fn("contract")
		.expect("contract handler");

	let Outcome = Handler(&Fixture).expect("renders the contract from members");

	assert_eq!(Outcome.Command, "Schema::Members");

	assert_eq!(Outcome.Gate, "boundary schemas present");

	let Written =
		std::fs::read_to_string(Root.join("Target/Substitute/Contract.rs"))
			.expect("writes Contract.rs");

	assert!(Written.contains("boundary schemas: 1 schema(s), 5 member(s)"));

	assert!(Written.contains("pub trait ITerminal {"));

	assert!(
		!Written.contains("getLoggerEntry"),

		"a private member is left out of the public contract"
	);

	assert!(
		Written.contains("fn download(&self);"),

		"a modifier recorded as the member name resolves to the real name in \
		 the signature"
	);

	assert!(
		!Written.contains("fn async(&self);"),

		"the modifier word is not rendered as a method name"
	);

	assert_eq!(
		Written.matches("fn get(&self);").count(),

		1,

		"overloads with the same name render once"
	);

	assert!(
		Written.contains(
			"/// property onDidChange: onDidChange: Event<ITerminal>"
		)
	);

	assert_eq!(Outcome.Digest, Projective::File::Digest_Of::Fn(&Written));

	let _ = std::fs::remove_dir_all(&Root);
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;

use LibraryMaintain::Build::Driver::Substitute;
