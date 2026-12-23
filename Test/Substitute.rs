//! # LibraryMaintain::Test::Substitute: the substitution driver folds the plan and renders its artefacts
//!
//! ## Contract
//!
//! - `Store::Procedure::Plan(&Port, "Substitute", <Service>)`: derives one
//!   `Pending` step per non-retire hook in port order: `resolve`, `contract`,
//!   `lower`, `wire`, `verify`, `settle`.
//! - `Substitute::Run(&Plan, &Context) -> (Vec<Store::Step::Type>, Result<(),
//!   String>)`: marks `resolve` `Ran` with command `Store::Service::Read` and
//!   gate `service declared`, refuses `contract` when no store exists, and
//!   leaves later steps `Pending`.
//! - `Substitute::Handler_For(&str) -> Option<Handler>`: resolves each hook in
//!   `Store::Procedure::Substitute_Handlers` to its handler, and returns `None`
//!   for `retire` and an unknown hook. A one-step plan for each hook reaches
//!   that handler through the runner and is marked `Ran` or `Refused`, never
//!   refused as an unknown hook.
//! - `contract` renders `Target/Substitute/Contract.rs` from the boundary
//!   schemas (a `pub trait` per schema, private members omitted, overloads
//!   deduplicated, modifier names resolved) or, with no schema rows, from the
//!   `Editor` plan pilot (`pub struct` fields and operation comments).
//! - `lower` renders `Target/Substitute/Provider.rs` from `Contract.rs` and
//!   refuses an absent contract file by name; `wire` renders
//!   `Target/Substitute/Wire.rs` from reaching channels or an in-process node
//!   service with node consumers and refuses when none reaches; `settle`
//!   digests `settle|<Service>` with gate `Every_Settled_Step_Has_A_Receipt`;
//!   `verify` reports `Store::Check::Run::Fn` and `0 diagnostics`.
//! - `MUST NOT` accept a hand-written plan: every case drives the real
//!   `Store::Procedure::Plan` and `Advance` (mechanism: `Planned` reads
//!   `Store::Port::Defaults`).
//! - Refuses a hook without a handler or an artefact render failure by its own
//!   message (mechanism: `Result` asserted by message).
//!
//! ## Limits
//!
//! - Proves the driver and artefact text in scratch directories; it does not
//!   test `Substitute::CLI`, the store persistence after `Run`, or a successful
//!   `verify` against a populated store.
//! - Scratch directories live under the system temporary directory and are
//!   removed at the end of each test.
//!
//! Test harness: `Planned`, `Context` and `DispatchContext` build the port
//! plan and fixture contexts shared by the test cases.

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

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;
use LibraryMaintain::Build::Substitute;

/// The planned steps for `Procedure/Substitute`, read from
/// `Store::Port::Defaults`.
fn Planned() -> Vec<Store::Step::Type> {
	let Port = Store::Port::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Procedure/Substitute")
		.expect("the substitute port is declared");

	Store::Procedure::Plan(
		&Port,
		"Substitute",
		"terminalService@vs/terminal.ts",
	)
	.expect("plans the substitute steps")
}

/// The fixture context handed to the handlers: node and browser/common
/// consumers for `terminalService@vs/terminal.ts`.
fn Context() -> Substitute::Context {
	let mut Consumers = BBTreeMap::new();

	Consumers.insert(String::from("node"), 2usize);

	Consumers.insert(String::from("browser/common"), 1usize);

	Substitute::Context {
		Consumers,

		Dependents:3,

		Environment:Vec::new(),

		Holes:0,

		Knowledge:PathBuf::from("Knowledge.redb"),

		Module:String::from("vs/terminal.ts"),

		Rest:String::from("Rest"),

		Root:PathBuf::from("../.."),

		Service:String::from("terminalService@vs/terminal.ts"),

		Side:String::from("node"),

		Symbol:String::from("ITerminalService"),
	}
}

/// A context whose handlers fail safely without touching the tree: the store
/// is absent, the contract file is absent and the Rest binary is absent.
fn DispatchContext() -> (Substitute::Context, PathBuf) {
	let Root = std::env::temp_dir()
		.join(format!("maintain-substitute-dispatch-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("scratch directory");

	let mut Fixture = Context();

	Fixture.Knowledge = Root.join("Knowledge.redb");

	Fixture.Rest = Root.join("Rest-absent").display().to_string();

	Fixture.Root = Root.clone();

	(Fixture, Root)
}

/// Assert the plan derives one `Pending` step per non-retire substitute hook
/// in port order.
#[test]
fn plan_derives_one_pending_step_per_substitute_hook_in_order() {
	let Steps = Planned();

	assert_eq!(
		Steps.iter().map(|Each| Each.ID.as_str()).collect::<Vec<_>>(),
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

/// Assert `Run` marks `resolve` `Ran`, refuses `contract` by name without a
/// store and leaves later steps `Pending`.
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
		.find(|Each| Each.ID == "Procedure/Substitute/resolve")
		.expect("the resolve step survives");

	assert_eq!(Resolve.Outcome, "Ran");

	assert_eq!(Resolve.Command, "Store::Service::Read");

	assert_eq!(Resolve.Gate, "service declared");

	assert_eq!(
		Steps
			.iter()
			.find(|Each| Each.ID == "Procedure/Substitute/contract")
			.expect("the contract step survives")
			.Outcome,
		"Refused"
	);

	for Step in Steps.iter().skip(2) {
		assert_eq!(Step.Outcome, "Pending", "later steps stay pending");
	}
}

/// Assert the `settle` handler digests `settle|<Service>` and names its
/// command and gate.
#[test]
fn settle_handler_digests_the_service_key() {
	let Handler = Substitute::Handler_For("settle").expect("settle handler");

	let Outcome = Handler(&Context()).expect("settle names its digest");

	assert_eq!(
		Outcome.Digest,
		Projective::File::Digest_Of("settle|terminalService@vs/terminal.ts")
	);

	assert_eq!(Outcome.Command, "Substitute::Settle");

	assert_eq!(Outcome.Gate, "Every_Settled_Step_Has_A_Receipt");
}

/// Assert the `verify` handler reports `Store::Check::Run::Fn` and `0
/// diagnostics` with no store file present.
#[test]
fn verify_handler_reports_zero_diagnostics_without_a_store() {
	let Handler = Substitute::Handler_For("verify").expect("verify handler");

	let Outcome = Handler(&Context()).expect("verify without a store");

	assert_eq!(Outcome.Command, "Store::Check::Run::Fn");

	assert_eq!(Outcome.Gate, "0 diagnostics");
}

/// Assert every substitute hook resolves to a handler and a one-step plan
/// reaches that handler through the runner, while `retire` and unknown hooks
/// return `None`.
#[test]
fn every_substitute_hook_has_a_handler_arm() {
	let Plan = Planned();

	let (Fixture, Root) = DispatchContext();

	for Hook in Store::Procedure::Substitute_Handlers {
		assert!(
			Substitute::Handler_For(Hook).is_some(),
			"Handler_For resolves `{Hook}`"
		);

		let Step = Plan
			.iter()
			.find(|Each| Each.ID.rsplit('/').next() == Some(Hook))
			.unwrap_or_else(|| panic!("the plan has a step for `{Hook}`"))
			.clone();

		let (Steps, Outcome) = Substitute::Run(&[Step], &Fixture);

		if let Err(Cause) = &Outcome {
			assert!(
				!Cause.contains(&format!("unknown substitute hook: {Hook}")),
				"the runner dispatches `{Hook}` to its handler, got: {Cause}"
			);
		}

		let Folded = Steps
			.iter()
			.find(|Each| Each.ID.ends_with(&format!("/{Hook}")))
			.expect("the dispatched step survives");

		assert!(
			Folded.Outcome == "Ran" || Folded.Outcome == "Refused",
			"the runner marks `{Hook}` Ran or Refused, got: {}",
			Folded.Outcome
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

	let _ = std::fs::remove_dir_all(&Root);
}

/// Assert `contract` renders the `Editor` plan pilot as structs and operation
/// comments with a matching digest.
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
			Derivation:String::from("test"),

			Digest:Projective::File::Digest_Of(Text),

			ID:String::from("Editor"),

			Revision:String::from("test"),

			Schema:String::from("Land.BehaviouralIR/0"),

			Text:String::from(Text),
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

	assert_eq!(Outcome.Digest, Projective::File::Digest_Of(&Written));

	let _ = std::fs::remove_dir_all(&Root);
}

/// Assert `lower` refuses an absent contract and renders an impl with
/// `todo!()` methods from a contract file.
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

	std::fs::write(
		Root.join("Target/Substitute/Contract.rs"),
		"// generated\n\npub struct Position {\n	pub lineNumber: \
	                u32,\n}\n// operation Position::with\n// operation \
	                Position::delta\n",
	)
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

	assert_eq!(Outcome.Digest, Projective::File::Digest_Of(&Written));

	let _ = std::fs::remove_dir_all(&Root);
}

/// Assert `wire` renders reaching channels and refuses a service no channel
/// reaches by name.
#[test]
fn wire_refuses_when_no_channel_reaches_and_renders_the_reaching_channels() {
	let Root = std::env::temp_dir()
		.join(format!("maintain-substitute-wire-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("scratch directory");

	let Knowledge = Root.join("Knowledge.redb");

	Store::Service::Write(
		&Knowledge,
		&[Store::Service::Type {
			Dependents:1,

			Derivation:String::from("test"),

			ID:String::from("terminalService"),

			Line:Some(1),

			Module:String::from("vs/terminal.ts"),

			Resolution:Store::Service::Resolution {
				Evidence:String::from("createDecorator"),

				Key:String::from("Id"),

				Mechanism:String::from("createDecorator"),

				Module:String::from("vs/instantiation.ts"),
			},

			Side:String::from("node"),

			SourceSha256:None,

			Symbol:String::from("ITerminalService"),

			Type:String::new(),
		}],
	)
	.expect("writes the service");

	Store::Channel::Write(
		&Knowledge,
		&[Store::Channel::Type {
			Derivation:String::from("test"),

			ID:String::from("terminal"),

			Line:Some(1),

			Module:String::from("vs/terminalIPC.ts"),

			Service:String::new(),

			Side:String::from("node"),

			SourceSha256:None,

			Target:String::from("new TerminalChannel(terminalService)"),
		}],
	)
	.expect("writes the channel");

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

	assert!(Written.contains("terminal@vs/terminalIPC.ts"));

	assert_eq!(Outcome.Digest, Projective::File::Digest_Of(&Written));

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

/// Assert `wire` renders an in-process note with the node consumer count for a
/// node service with node consumers.
#[test]
fn wire_renders_an_in_process_note_for_a_node_service_with_node_consumers() {
	let Root = std::env::temp_dir()
		.join(format!("maintain-substitute-inprocess-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("scratch directory");

	let Knowledge = Root.join("Knowledge.redb");

	let Service = Store::Service::Type {
		Dependents:2,

		Derivation:String::from("test"),

		ID:String::from("agentHostStateManager"),

		Line:Some(1),

		Module:String::from("vs/agentHostStateManager.ts"),

		Resolution:Store::Service::Resolution {
			Evidence:String::from("createDecorator"),

			Key:String::from("Id"),

			Mechanism:String::from("createDecorator"),

			Module:String::from("vs/instantiation.ts"),
		},

		Side:String::from("node"),

		SourceSha256:None,

		Symbol:String::from("IAgentHostStateManager"),

		Type:String::new(),
	};

	Store::Service::Write(&Knowledge, &[Service]).expect("writes the service");

	let Key = "agentHostStateManager@vs/agentHostStateManager.ts";

	Store::Consumer::Write(
		&Knowledge,
		&vec![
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
		],
	)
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

	assert_eq!(Outcome.Digest, Projective::File::Digest_Of(&Written));

	let _ = std::fs::remove_dir_all(&Root);
}

/// Assert `contract` renders a trait from boundary schema members, omitting
/// private members, deduplicating overloads and resolving modifier names.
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
			Channels:Vec::new(),

			Holes:0,

			Proxies:Vec::new(),

			Schemas:vec![format!("{Module}#ITerminal")],

			Service:Key.clone(),
		}],
	)
	.expect("writes the boundary");

	Store::Schema::Write(
		&Knowledge,
		&[Store::Schema::Type {
			Derivation:String::from("test"),

			Extends:Vec::new(),

			Holes:Vec::new(),

			ID:format!("{Module}#ITerminal"),

			Kind:String::from("interface"),

			Line:Some(1),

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

			Module:String::from(Module),

			Name:String::from("ITerminal"),

			Side:String::from("both"),

			SourceSha256:None,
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

	assert_eq!(Outcome.Digest, Projective::File::Digest_Of(&Written));

	let _ = std::fs::remove_dir_all(&Root);
}

/// Assert `lower` renders a provider struct and trait impl with `todo!()`
/// methods for a trait contract.
#[test]
fn lower_renders_a_provider_impl_for_a_trait_contract() {
	let Root = std::env::temp_dir().join(format!(
		"maintain-substitute-lower-trait-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(Root.join("Target/Substitute"))
		.expect("scratch directory");

	std::fs::write(
		Root.join("Target/Substitute/Contract.rs"),
		"// generated\n\npub trait ILoggerService {\n	fn \
	                createLogger(&self); // createLogger(...)\n	fn \
	                getLogger(&self); // getLogger(...)\n}\n",
	)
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

	assert_eq!(Outcome.Digest, Projective::File::Digest_Of(&Written));

	let _ = std::fs::remove_dir_all(&Root);
}
