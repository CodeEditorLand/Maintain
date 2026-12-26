//! # Test::Substitute::Render::wire_renders_an_in_process_note_for_a_node_service_with_node_consumers: Assert `wire` renders an in-process note with the node consumer count for a

/// Assert `wire` renders an in-process note with the node consumer count for a
/// node service with node consumers.
#[test]
fn Fn() {

	let Root = std::env::temp_dir()
		.join(format!("maintain-substitute-inprocess-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("scratch directory");

	let Knowledge = Root.join("Knowledge.redb");

	let Service = Store::Contract::Service::Type {
		Dependents:2,

		Derivation:String::from("test"),

		ID:String::from("agentHostStateManager"),

		Line:Some(1),

		Module:String::from("vs/agentHostStateManager.ts"),

		Resolution:Store::Contract::Service::Resolution {
			Evidence:String::from("createDecorator"),

			Key:String::from("Id"),

			Mechanism:String::from("createDecorator"),

			Module:String::from("vs/instantiation.ts"),
		},

		Side:String::from("node"),

		SourceSHA256:None,

		Symbol:String::from("IAgentHostStateManager"),

		Type:String::new(),
	};

	Store::Contract::Service::Write(&Knowledge, &[Service])
		.expect("writes the service");

	let Key = "agentHostStateManager@vs/agentHostStateManager.ts";

	Store::Projection::Consumer::Write(
		&Knowledge,

		&vec![
			Store::Projection::Consumer::Type {
				Service:String::from(Key),

				Symbol:String::from("IAgentHostStateManager"),

				Module:String::from("vs/agentHost/node/agentHostMain.ts"),

				Context:String::from("node"),
			},

			Store::Projection::Consumer::Type {
				Service:String::from(Key),

				Symbol:String::from("IAgentHostStateManager"),

				Module:String::from(
					"vs/agentHost/node/agentHostChatOwnershipService.ts",
				),

				Context:String::from("node"),
			},
		],
	)
	.expect("writes the consumers");

	let mut Fixture = crate::Support::Context::Fn();

	Fixture.Knowledge = Knowledge.clone();

	Fixture.Root = Root.clone();

	Fixture.Service = String::from(Key);

	Fixture.Side = String::from("node");

	let Handler =
		Substitute::Pipeline::Handler_For::Fn("wire").expect("wire handler");

	let Outcome = Handler(&Fixture).expect("renders the in-process wire note");

	assert_eq!(Outcome.Command, "Consumer::Node");

	assert_eq!(Outcome.Gate, "node consumers present");

	let Written =
		std::fs::read_to_string(Root.join("Target/Substitute/Wire.rs"))
			.expect("writes Wire.rs");

	assert!(Written.contains("in-process"));

	assert!(Written.contains("pub const MODE: &str = \"in-process\";"));

	assert!(Written.contains("pub const CONSUMERS: usize = 2;"));

	assert_eq!(Outcome.Digest, Projective::File::Digest_Of::Fn(&Written));

	let _ = std::fs::remove_dir_all(&Root);
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;

use LibraryMaintain::Build::Driver::Substitute;
