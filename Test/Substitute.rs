//! Tests for `Build::Substitute`, the substitution runner's functional
//! driver.
//!
//! ## What this is
//!
//! `Run` folds the derived substitution plan through
//! `Store::Procedure::Advance`: `resolve` digests the service row with its
//! boundary holes and consumer mix, `contract` is refused by name until its
//! effect is wired, and the fold stops so the remaining steps stay `Pending`.
//! Every hook in `Store::Procedure::Substitute_Handlers` has a handler arm and
//! resolves to a handler; `settle` names its digest, command and gate;
//! `verify` reports the zero-diagnostic outcome without a store.
//!
//! ## What it refuses
//!
//! - A hand-written plan: every case drives the real `Store::Procedure::Plan`
//!   and `Advance`, so a hook that stops resolving fails by name.
//! - A silent pass: a refusal is asserted by its own message.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::{collections::BTreeMap, path::PathBuf};

use Maintain::Build::Substitute;

/// The planned steps for `Procedure/Substitute`.
fn Planned() -> Vec<Store::Step::Type> {
	let Port = Store::Port::Defaults()
		.into_iter()
		.find(|Each| Each.Id == "Procedure/Substitute")
		.expect("the substitute port is declared");

	Store::Procedure::Plan(
		&Port,
		"Substitute",
		"terminalService@vs/terminal.ts",
	)
	.expect("plans the substitute steps")
}

/// The fixture context the handlers digest.
fn Context() -> Substitute::Context {
	let mut Consumers = BTreeMap::new();

	Consumers.insert(String::from("node"), 2usize);

	Consumers.insert(String::from("browser/common"), 1usize);

	Substitute::Context {
		Service:String::from("terminalService@vs/terminal.ts"),

		Symbol:String::from("ITerminalService"),

		Module:String::from("vs/terminal.ts"),

		Side:String::from("node"),

		Dependents:3,

		Holes:0,

		Consumers,

		Knowledge:PathBuf::from("Knowledge.redb"),

		Root:PathBuf::from("../.."),

		Rest:String::from("Rest"),

		Environment:Vec::new(),
	}
}

#[test]
fn plan_derives_one_pending_step_per_substitute_hook_in_order() {
	let Steps = Planned();

	assert_eq!(
		Steps.iter().map(|Each| Each.Id.as_str()).collect::<Vec<_>>(),
		vec![
			"Procedure/Substitute/resolve",
			"Procedure/Substitute/contract",
			"Procedure/Substitute/lower",
			"Procedure/Substitute/wire",
			"Procedure/Substitute/verify",
			"Procedure/Substitute/settle",
		],
		"the plan has one step per non-retire substitute hook, in port order"
	);

	for Step in &Steps {
		assert_eq!(Step.Procedure, "Procedure/Substitute");

		assert_eq!(Step.Outcome, "Pending");
	}
}

#[test]
fn run_folds_resolve_to_ran_and_refuses_contract_when_no_store() {
	let Plan = Planned();

	let (Steps, Outcome) = Substitute::Run(&Plan, &Context());

	let Cause = Outcome.expect_err("the store is absent at contract");

	assert!(
		Cause.contains("contract refused"),
		"the refusal names the contract cause, got: {Cause}"
	);

	let Resolve = Steps
		.iter()
		.find(|Each| Each.Id == "Procedure/Substitute/resolve")
		.expect("the resolve step survives");

	assert_eq!(Resolve.Outcome, "Ran");

	assert_eq!(Resolve.Command, "Store::Service::Read");

	assert_eq!(Resolve.Gate, "service declared");

	let Contract = Steps
		.iter()
		.find(|Each| Each.Id == "Procedure/Substitute/contract")
		.expect("the contract step survives");

	assert_eq!(Contract.Outcome, "Refused");

	for Step in Steps.iter().skip(2) {
		assert_eq!(Step.Outcome, "Pending", "later steps stay pending");
	}
}

#[test]
fn settle_handler_digests_the_service_key() {
	let Handler = Substitute::Handler_For("settle").expect("settle handler");

	let Outcome = Handler(&Context()).expect("settle names its digest");

	assert_eq!(
		Outcome.Digest,
		Store::Model::Digest_Of("settle|terminalService@vs/terminal.ts")
	);

	assert_eq!(Outcome.Command, "Substitute::Settle");

	assert_eq!(Outcome.Gate, "Every_Settled_Step_Has_A_Receipt");
}

#[test]
fn verify_handler_reports_zero_diagnostics_without_a_store() {
	let Handler = Substitute::Handler_For("verify").expect("verify handler");

	let Outcome = Handler(&Context()).expect("verify without a store");

	assert_eq!(Outcome.Command, "Store::Check::Run");

	assert_eq!(Outcome.Gate, "0 diagnostics");
}

#[test]
fn every_substitute_hook_has_a_handler_arm() {
	let Source = include_str!("../Configuration/Source/Build/Substitute.rs");

	for Hook in Store::Procedure::Substitute_Handlers {
		assert!(
			Source.contains(&format!("\"{Hook}\"")),
			"the substitute runner has a handler arm for `{Hook}`"
		);

		assert!(
			Substitute::Handler_For(Hook).is_some(),
			"Handler_For resolves `{Hook}`"
		);
	}

	assert!(
		Substitute::Handler_For("retire").is_none(),
		"retire is terminal and has no handler"
	);

	assert!(
		Substitute::Handler_For("bogus").is_none(),
		"an unknown hook has no handler"
	);
}

#[test]
fn contract_renders_the_pilot_contract_from_the_editor_plan() {
	let Root = std::env::temp_dir()
		.join(format!("maintain-substitute-contract-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("scratch directory");

	let Knowledge = Root.join("Knowledge.redb");

	let Text = r#"{"Schema":"Land.BehaviouralIR/0","Module":{"Type":[{"Name":"Position","Field":[{"Name":"lineNumber","Type":"U32"},{"Name":"column","Type":"U32"}],"Operation":[{"Name":"with"}]}]}}"#;

	Store::Plan::Write(
		&Knowledge,
		&[Store::Plan::Type {
			Id:String::from("Editor"),

			Schema:String::from("Land.BehaviouralIR/0"),

			Revision:String::from("test"),

			Text:String::from(Text),

			Digest:Store::Model::Digest_Of(Text),

			Derivation:String::from("test"),
		}],
	)
	.expect("writes the Editor plan");

	let mut Fixture = Context();

	Fixture.Knowledge = Knowledge.clone();

	Fixture.Root = Root.clone();

	let Handler =
		Substitute::Handler_For("contract").expect("contract handler");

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

	assert!(Written.contains("// operation Position::with"));

	assert_eq!(Outcome.Digest, Store::Model::Digest_Of(&Written));

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn lower_renders_the_provider_from_the_contract() {
	let Root = std::env::temp_dir()
		.join(format!("maintain-substitute-lower-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(Root.join("Target/Substitute"))
		.expect("scratch directory");

	let mut Fixture = Context();

	Fixture.Root = Root.clone();

	let Handler = Substitute::Handler_For("lower").expect("lower handler");

	let Cause = match Handler(&Fixture) {
		Ok(_) => panic!("the contract file is absent"),

		Err(Cause) => Cause,
	};

	assert!(
		Cause.contains("contract file is absent"),
		"the refusal names the absent contract, got: {Cause}"
	);

	let Contract = "// generated\n\npub struct Position {\n	pub lineNumber: \
	                u32,\n}\n// operation Position::with\n// operation \
	                Position::delta\n";

	std::fs::write(Root.join("Target/Substitute/Contract.rs"), Contract)
		.expect("writes the contract");

	let Outcome = Handler(&Fixture).expect("renders the provider");

	assert_eq!(Outcome.Command, "Lower::Provider");

	assert_eq!(Outcome.Gate, "contract present");

	let Written =
		std::fs::read_to_string(Root.join("Target/Substitute/Provider.rs"))
			.expect("writes the provider");

	assert!(Written.contains("impl Position {"));

	assert!(
		Written.contains("pub fn with(&self) { todo!(\"Position::with\") }")
	);

	assert!(Written.contains("pub fn delta(&self)"));

	assert_eq!(Outcome.Digest, Store::Model::Digest_Of(&Written));

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn wire_refuses_when_no_channel_reaches_and_renders_the_reaching_channels() {
	let Root = std::env::temp_dir()
		.join(format!("maintain-substitute-wire-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("scratch directory");

	let Knowledge = Root.join("Knowledge.redb");

	let Service = Store::Service::Type {
		Id:String::from("terminalService"),

		Symbol:String::from("ITerminalService"),

		Type:String::new(),

		Module:String::from("vs/terminal.ts"),

		Line:Some(1),

		SourceSha256:None,

		Side:String::from("node"),

		Dependents:1,

		Resolution:Store::Service::Resolution {
			Mechanism:String::from("createDecorator"),

			Module:String::from("vs/instantiation.ts"),

			Key:String::from("Id"),

			Evidence:String::from("createDecorator"),
		},

		Derivation:String::from("test"),
	};

	Store::Service::Write(&Knowledge, &[Service]).expect("writes the service");

	let Channel = Store::Channel::Type {
		Id:String::from("terminal"),

		Target:String::from("new TerminalChannel(terminalService)"),

		Service:String::new(),

		Module:String::from("vs/terminalIpc.ts"),

		Line:Some(1),

		SourceSha256:None,

		Side:String::from("node"),

		Derivation:String::from("test"),
	};

	Store::Channel::Write(&Knowledge, &[Channel]).expect("writes the channel");

	let mut Fixture = Context();

	Fixture.Knowledge = Knowledge.clone();

	Fixture.Root = Root.clone();

	Fixture.Service = String::from("terminalService@vs/terminal.ts");

	let Handler = Substitute::Handler_For("wire").expect("wire handler");

	let Outcome = Handler(&Fixture).expect("renders the wire note");

	assert_eq!(Outcome.Command, "Channel::Reach");

	assert_eq!(Outcome.Gate, "channel reach present");

	let Written =
		std::fs::read_to_string(Root.join("Target/Substitute/Wire.rs"))
			.expect("writes Wire.rs");

	assert!(Written.contains("pub const CHANNELS"));

	assert!(Written.contains("terminal@vs/terminalIpc.ts"));

	assert_eq!(Outcome.Digest, Store::Model::Digest_Of(&Written));

	let mut Unreached = Context();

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

#[test]
fn wire_renders_an_in_process_note_for_a_node_service_with_node_consumers() {
	let Root = std::env::temp_dir()
		.join(format!("maintain-substitute-inprocess-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("scratch directory");

	let Knowledge = Root.join("Knowledge.redb");

	let Service = Store::Service::Type {
		Id:String::from("agentHostStateManager"),

		Symbol:String::from("IAgentHostStateManager"),

		Type:String::new(),

		Module:String::from("vs/agentHostStateManager.ts"),

		Line:Some(1),

		SourceSha256:None,

		Side:String::from("node"),

		Dependents:2,

		Resolution:Store::Service::Resolution {
			Mechanism:String::from("createDecorator"),

			Module:String::from("vs/instantiation.ts"),

			Key:String::from("Id"),

			Evidence:String::from("createDecorator"),
		},

		Derivation:String::from("test"),
	};

	Store::Service::Write(&Knowledge, &[Service]).expect("writes the service");

	let Key = "agentHostStateManager@vs/agentHostStateManager.ts";

	let Consumers = vec![
		Store::Consumer::Type {
			Service:String::from(Key),

			Symbol:String::from("IAgentHostStateManager"),

			Module:String::from("vs/agentHost/node/agentHostMain.ts"),

			Context:String::from("node"),
		},
		Store::Consumer::Type {
			Service:String::from(Key),

			Symbol:String::from("IAgentHostStateManager"),

			Module:String::from(
				"vs/agentHost/node/agentHostChatOwnershipService.ts",
			),

			Context:String::from("node"),
		},
	];

	Store::Consumer::Write(&Knowledge, &Consumers)
		.expect("writes the consumers");

	let mut Fixture = Context();

	Fixture.Knowledge = Knowledge.clone();

	Fixture.Root = Root.clone();

	Fixture.Service = String::from(Key);

	Fixture.Side = String::from("node");

	let Handler = Substitute::Handler_For("wire").expect("wire handler");

	let Outcome = Handler(&Fixture).expect("renders the in-process wire note");

	assert_eq!(Outcome.Command, "Consumer::Node");

	assert_eq!(Outcome.Gate, "node consumers present");

	let Written =
		std::fs::read_to_string(Root.join("Target/Substitute/Wire.rs"))
			.expect("writes Wire.rs");

	assert!(Written.contains("in-process"));

	assert!(Written.contains("pub const CONSUMERS:usize = 2;"));

	assert_eq!(Outcome.Digest, Store::Model::Digest_Of(&Written));

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn contract_renders_a_trait_from_the_boundary_schema_members() {
	let Root = std::env::temp_dir()
		.join(format!("maintain-substitute-schema-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("scratch directory");

	let Knowledge = Root.join("Knowledge.redb");

	let Module = "vs/terminal.ts";

	let Key = format!("terminalService@{Module}");

	Store::Boundary::Write(
		&Knowledge,
		&[Store::Boundary::Type {
			Service:Key.clone(),

			Channels:Vec::new(),

			Proxies:Vec::new(),

			Schemas:vec![format!("{Module}#ITerminal")],

			Holes:0,
		}],
	)
	.expect("writes the boundary");

	Store::Schema::Write(
		&Knowledge,
		&[Store::Schema::Type {
			Id:format!("{Module}#ITerminal"),

			Kind:String::from("interface"),

			Name:String::from("ITerminal"),

			Module:String::from(Module),

			Line:Some(1),

			SourceSha256:None,

			Side:String::from("both"),

			Extends:Vec::new(),

			Members:vec![
				Store::Schema::Member {
					Name:String::from("get"),

					Kind:String::from("method"),

					Signature:String::from(
						"get(id: number): ITerminal | undefined",
					),
				},
				Store::Schema::Member {
					Name:String::from("get"),

					Kind:String::from("method"),

					Signature:String::from("get(): ITerminal[]"),
				},
				Store::Schema::Member {
					Name:String::from("onDidChange"),

					Kind:String::from("property"),

					Signature:String::from("onDidChange: Event<ITerminal>"),
				},
				Store::Schema::Member {
					Name:String::from("private"),

					Kind:String::from("method"),

					Signature:String::from(
						"private getLoggerEntry(id: string)",
					),
				},
				Store::Schema::Member {
					Name:String::from("async"),

					Kind:String::from("method"),

					Signature:String::from("async download(resource: URI)"),
				},
			],

			Holes:Vec::new(),

			Derivation:String::from("test"),
		}],
	)
	.expect("writes the schema");

	let mut Fixture = Context();

	Fixture.Knowledge = Knowledge.clone();

	Fixture.Root = Root.clone();

	Fixture.Service = Key;

	let Handler =
		Substitute::Handler_For("contract").expect("contract handler");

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
		Written
			.contains("// property onDidChange: onDidChange: Event<ITerminal>")
	);

	assert_eq!(Outcome.Digest, Store::Model::Digest_Of(&Written));

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn lower_renders_a_provider_impl_for_a_trait_contract() {
	let Root = std::env::temp_dir().join(format!(
		"maintain-substitute-lower-trait-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(Root.join("Target/Substitute"))
		.expect("scratch directory");

	let Contract = "// generated\n\npub trait ILoggerService {\n	fn \
	                createLogger(&self); // createLogger(...)\n	fn \
	                getLogger(&self); // getLogger(...)\n}\n";

	std::fs::write(Root.join("Target/Substitute/Contract.rs"), Contract)
		.expect("writes contract");

	let mut Fixture = Context();

	Fixture.Root = Root.clone();

	let Handler = Substitute::Handler_For("lower").expect("lower handler");

	let Outcome = Handler(&Fixture).expect("renders the provider");

	let Written =
		std::fs::read_to_string(Root.join("Target/Substitute/Provider.rs"))
			.expect("writes provider");

	assert!(Written.contains("pub struct ILoggerServiceProvider;"));

	assert!(
		Written.contains("impl ILoggerService for ILoggerServiceProvider {")
	);

	assert!(Written.contains(
		"fn createLogger(&self) { todo!(\"ILoggerService::createLogger\") }"
	));

	assert!(Written.contains(
		"fn getLogger(&self) { todo!(\"ILoggerService::getLogger\") }"
	));

	assert_eq!(Outcome.Digest, Store::Model::Digest_Of(&Written));

	let _ = std::fs::remove_dir_all(&Root);
}
