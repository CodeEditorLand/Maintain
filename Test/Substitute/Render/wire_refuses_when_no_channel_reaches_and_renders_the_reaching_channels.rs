//! # Test::Substitute::Render::wire_refuses_when_no_channel_reaches_and_renders_the_reaching_channels: Assert `wire` renders reaching channels and refuses a service no channel

/// Assert `wire` renders reaching channels and refuses a service no channel
/// reaches by name.
#[test]
fn Fn() {

	let Root = std::env::temp_dir()
		.join(format!("maintain-substitute-wire-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("scratch directory");

	let Knowledge = Root.join("Knowledge.redb");

	Store::Contract::Service::Write(
		&Knowledge,

		&[Store::Contract::Service::Type {
			Dependents:1,

			Derivation:String::from("test"),

			ID:String::from("terminalService"),

			Line:Some(1),

			Module:String::from("vs/terminal.ts"),

			Resolution:Store::Contract::Service::Resolution {
				Evidence:String::from("createDecorator"),

				Key:String::from("Id"),

				Mechanism:String::from("createDecorator"),

				Module:String::from("vs/instantiation.ts"),
			},

			Side:String::from("node"),

			SourceSHA256:None,

			Symbol:String::from("ITerminalService"),

			Type:String::new(),
		}],
	)
	.expect("writes the service");

	Store::Contract::Channel::Write(
		&Knowledge,

		&[Store::Contract::Channel::Type {
			Derivation:String::from("test"),

			ID:String::from("terminal"),

			Line:Some(1),

			Module:String::from("vs/terminalIPC.ts"),

			Service:String::new(),

			Side:String::from("node"),

			SourceSHA256:None,

			Target:String::from("new TerminalChannel(terminalService)"),
		}],
	)
	.expect("writes the channel");

	let mut Fixture = crate::Support::Context::Fn();

	Fixture.Knowledge = Knowledge.clone();

	Fixture.Root = Root.clone();

	Fixture.Service = String::from("terminalService@vs/terminal.ts");

	let Handler =
		Substitute::Pipeline::Handler_For::Fn("wire").expect("wire handler");

	let Outcome = Handler(&Fixture).expect("renders the wire note");

	assert_eq!(Outcome.Command, "Channel::Reach");

	assert_eq!(Outcome.Gate, "channel reach present");

	let Written =
		std::fs::read_to_string(Root.join("Target/Substitute/Wire.rs"))
			.expect("writes Wire.rs");

	assert!(Written.contains("pub const CHANNELS: &[&str]"));

	assert!(Written.contains("terminal@vs/terminalIPC.ts"));

	assert_eq!(Outcome.Digest, Projective::File::Digest_Of::Fn(&Written));

	let mut Unreached = crate::Support::Context::Fn();

	Unreached.Knowledge = Knowledge.clone();

	Unreached.Root = Root.clone();

	Unreached.Service = String::from("otherService@vs/other.ts");

	let Cause = match Handler(&Unreached) {
		Ok(_) => panic!("no channel reaches the service"),

		Err(Cause) => Cause,
	};

	assert!(
		Cause.contains("wire refused: no channel reaches"),

		"the refusal names the missing reach, got: {Cause}"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;

use LibraryMaintain::Build::Driver::Substitute;
