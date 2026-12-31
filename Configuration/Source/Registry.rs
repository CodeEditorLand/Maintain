//! # Registry: the one typed registry of codegen verbs, derivation gates and validators
//!
//! ## Contract
//!
//! - Holds Maintain's function-pointer registry rows: `Codegen_Verb` and
//!   `Codegen_Verbs()`, `Gate` and `Derivation_Gates()`, `Validator` and
//!   `Validators()`, the derived `Codegen_Operations()`/`Find_Codegen()`/
//!   `Codegen_Help()` consumers, `Ledger_Findings_From`/`Ledger_Findings()`
//!   and `Validate()`.
//! - The pure generation-registry data tables (`Schema`/`Generation_Schema`,
//!   `Owner`, `Ledger_Finding`, `Section`, `Ledger_Row`, `Generator`,
//!   `Derivation`, `Extra_Artifact`, `Input_Kind`/`Input_Declaration` and
//!   `Declare_*`, `CLI_Kind`/`CLI_Verb`, `Owners()`, `Findings()`,
//!   `Overlaps()`, `Splice_Allow()`, `Generators()`, `Derivations()`,
//!   `Other_Artifacts()`, `Find_Derivation()`, `CLI_Verbs()`) live in the
//!   lower `::GeneratorRegistry` owner so the `Implementation` leaf crate and
//!   every other lower consumer read them without Maintain.
//! - `Ledger`: the owned in-memory generation-ledger view derived from the same
//!   `Projection::Rows()` that renders `Store::Derived::Kind::
//!   GenerationRegistry` rows for cross-Element consumers such as Exchange (no
//!   parallel ledger mapping and no JSON round-trip).
//! - `Codegen_Verbs`: every `Codegen::Engine::Verb::Enum` spelling with its
//!   clap help description, enum order, build-operation order (or explicit
//!   non-operation classification) and dispatch function pointer. The owned
//!   generator ledger id is derived from the single `Generators()` `Verb` link
//!   through `Ledger_ID()`; no verb row authors it twice.
//! - `Derivation_Gates`: every `Gate::Derivation::Fn` outcome with its runner
//!   and declared inputs.
//! - `Validators`: every `Validate::Registry::All` checker with its runner and
//!   declared inputs.
//! - `Ledger_Findings(Root)`: fails on any missing, duplicate, unexpected or
//!   drifted row/section between the published `DerivedGenerationRegistry` rows
//!   and these typed tables (no JSON round-trip).
//! - `Validate()`: structural and cross-table checks (duplicates, empty
//!   columns, policy vs outputs, certificate in outputs, codegen verb links,
//!   operation/enum order, gate resolution, behavior domain id/version). It
//!   covers `Generators()`, `Derivations()` and `Other_Artifacts()` (Rest
//!   fact families, generated VS Code absorption consumers and the shared
//!   template/build/registry artifacts), sharing one ledger-id namespace and
//!   one gate-resolution table across derivations and other artifacts.

//! ## Limits
//!
//! - Behaviour stays typed in its owner: `Catalog::Behaviors` holds the
//!   per-domain Run/Emit/Check closures, `Codegen::Engine::Run::Fn` calls the
//!   `Run` pointer on the matching `Codegen_Verb`, and gate/validator runners
//!   stay in their modules. This module is the single metadata source.
//! - `Verb::Enum` and `Operations::Const` remain Rust/clap declarations;
//!   `Validate()` and `Test/Derivation/Registration.rs` compare them against
//!   `Codegen_Verbs` (names, help docs, enum order, operation order) so a hand
//!   edit that diverges fails the gate/test.
//! - `Gate::Fn` rows and `Gate::Generation` checks are not in
//!   `Derivation_Gates`; ledger `Gate` names owned by `Gate::Fn` resolve
//!   through `Gate.rs` source membership exactly as before.
//!
//! Because: generators, derivations, gates, validators and CLI verbs used to be
//! hand-edited in several lists and drifted; one typed table renders the ledger
//! and drives catalog, codegen dispatch, gate rows, validator rows and pins.

pub mod Ledger;

pub mod Projection;

/// One `Codegen` verb: enum variant, clap help, build order and dispatch.
#[derive(Clone, Copy)]
pub struct Codegen_Verb {
	pub Enum:crate::Codegen::Engine::Verb::Enum,

	pub Name:&'static str,

	pub Description:&'static str,

	/// 1-based position in `Codegen::Engine::All::Operations::Const`; `None`
	/// for a classified non-operation.
	pub Operation_Order:Option<u8>,

	/// Why this verb is deliberately not a build operation; empty when it is
	/// one.
	pub Non_Operation:&'static str,

	/// 1-based position in `Codegen::Engine::Verb::Enum` (clap help order).
	pub Enum_Order:u8,

	/// Dispatch target called by `Codegen::Engine::Run::Fn`.
	pub Run: fn(
		&std::path::Path,

		bool,
	) -> ::Generator::Runtime::Error::Result::Type<bool>,
}

/// One `Gate::Derivation` outcome.
#[derive(Clone, Copy)]
pub struct Gate {
	pub Name:&'static str,

	pub Description:&'static str,

	/// Whether the runner needs the resolved Land root.
	pub Needs_Root:bool,

	/// Explicit inputs that map changed files and generator rows to this gate.
	pub Inputs:&'static [Input_Declaration],

	pub Run:fn(&std::path::Path) -> Result<(), String>,
}

/// One registered static validator.
#[derive(Clone, Copy)]
pub struct Validator {
	pub Name:&'static str,

	pub Description:&'static str,

	/// Explicit inputs that map changed files and generator rows to this
	/// validator.
	pub Inputs:&'static [Input_Declaration],

	pub Run: fn(
		&::ValidateModel::Options::Struct,
	) -> ::ValidateModel::Report::Report,
}

/// Every `Codegen::Engine::Verb::Enum` variant in clap enum order.
pub fn Codegen_Verbs() -> &'static [Codegen_Verb] {
	static ROWS:&[Codegen_Verb] = &[
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::Product,

			Name:"Product",

			Description:"Merge the `Product*` variables into `product.json`.",

			Operation_Order:Some(1),

			Non_Operation:"",

			Enum_Order:1,

			Run:Run_Product,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::Identity,

			Name:"Identity",

			Description:"Emit the typed identity and fan the product document out.",

			Operation_Order:Some(2),

			Non_Operation:"",

			Enum_Order:2,

			Run:Run_Identity,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::Endpoint,

			Name:"Endpoint",

			Description:"Emit the Rust and TypeScript fixed-endpoint constants from the Common endpoint table.",

			Operation_Order:Some(3),

			Non_Operation:"",

			Enum_Order:3,

			Run:Run_Endpoint,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::Sync,

			Name:"Sync",

			Description:"Emit the handler registry and the IPC channel, route, define and stub mirrors.",

			Operation_Order:Some(4),

			Non_Operation:"",

			Enum_Order:4,

			Run:Run_Sync,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::Contract,

			Name:"Contract",

			Description:"Extract one upstream operation and write its Plan.",

			Operation_Order:Some(5),

			Non_Operation:"",

			Enum_Order:5,

			Run:Run_Contract,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::Reconcile,

			Name:"Reconcile",

			Description:"Compare the Plan against the Export that claims it.",

			Operation_Order:None,

			Non_Operation:"compares a Plan with an Export and emits nothing",

			Enum_Order:6,

			Run:Run_Reconcile,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::Tier,

			Name:"Tier",

			Description:"Emit the Wind tier mirror from the capability table.",

			Operation_Order:Some(6),

			Non_Operation:"",

			Enum_Order:7,

			Run:Run_Tier,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::DirectoryFence,

			Name:"DirectoryFence",

			Description:"Emit the three per-owner directory fences from `Runtime::Walk::Skip`.",

			Operation_Order:Some(7),

			Non_Operation:"",

			Enum_Order:8,

			Run:Run_DirectoryFence,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::Reverse,

			Name:"Reverse",

			Description:"Emit the Cocoon reverse route manifest, typed adapters and ExtHost protocol projection from the committed policy/facts.",

			Operation_Order:Some(8),

			Non_Operation:"",

			Enum_Order:9,

			Run:Run_Reverse,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::Services,

			Name:"Services",

			Description:"Emit the Sky bridge service-bag declarations from the authored manifest and the Rest fact rows.",

			Operation_Order:Some(14),

			Non_Operation:"",

			Enum_Order:10,

			Run:Run_Services,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::Transport,

			Name:"Transport",

			Description:"Emit the Rust transport manifest table and the Rust and TypeScript dispatch graphs from the Rest facts, Common IPC/SkyEvent registries, the derived ExtHostRPC protocol rows and Maintain reverse, handler and effect-claim tables.",

			Operation_Order:Some(15),

			Non_Operation:"",

			Enum_Order:11,

			Run:Run_Transport,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::DTO,

			Name:"DTO",

			Description:"Emit the Sky DTO declarations and Mountain DTO aliases from the Common DTO family manifest and the Mountain DTO classification.",

			Operation_Order:Some(16),

			Non_Operation:"",

			Enum_Order:12,

			Run:Run_DTO,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::Profiles,

			Name:"Profiles",

			Description:"Emit the per-route Cargo profile configs, pairings and aliases.",

			Operation_Order:None,

			Non_Operation:"emitted by Template::Profiles::Project and gated by TemplateCheck",

			Enum_Order:13,

			Run:Run_Profiles,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::MainThreadProtocol,

			Name:"MainThreadProtocol",

			Description:"Emit the Cocoon MainThread wire, ownership and parameter-shape table from Rest protocol facts and the authored policy.",

			Operation_Order:Some(9),

			Non_Operation:"",

			Enum_Order:14,

			Run:Run_MainThreadProtocol,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::Protocol,

			Name:"Protocol",

			Description:"Emit the Mountain/Vine RPC tables and Vine proto from Rest protocol facts and the typed protocol policy.",

			Operation_Order:Some(10),

			Non_Operation:"",

			Enum_Order:15,

			Run:Run_Protocol,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::LanguageFeatureSurface,

			Name:"LanguageFeatureSurface",

			Description:"Emit the Mountain ProviderType language-feature surface map from the upstream schema and protocol facts and the typed policy.",

			Operation_Order:Some(12),

			Non_Operation:"",

			Enum_Order:17,

			Run:Run_LanguageFeatureSurface,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::SkyBridgeAdapters,

			Name:"SkyBridgeAdapters",

			Description:"Emit the typed Sky bridge adapter module (registration tables, DTO decoders, handle map and owner guards) from Rest protocol facts, the generated MainThreadProtocol rows and the authored bridge policy.",

			Operation_Order:Some(13),

			Non_Operation:"",

			Enum_Order:18,

			Run:Run_SkyBridgeAdapters,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::DiagnosticRegistry,

			Name:"DiagnosticRegistry",

			Description:"Emit the generated TypeScript diagnostic code registry from the Hosted authored rows.",

			Operation_Order:Some(17),

			Non_Operation:"",

			Enum_Order:19,

			Run:Run_DiagnosticRegistry,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::EnvironmentRegistry,

			Name:"EnvironmentRegistry",

			Description:"Emit the typed Rust and TypeScript environment accessors from the Hosted environment-variable registry.",

			Operation_Order:Some(18),

			Non_Operation:"",

			Enum_Order:20,

			Run:Run_EnvironmentRegistry,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::URISchemeRegistry,

			Name:"URISchemeRegistry",

			Description:"Emit the Rust and TypeScript URI-scheme registry projections from the Common URI-scheme table.",

			Operation_Order:Some(19),

			Non_Operation:"",

			Enum_Order:21,

			Run:Run_URISchemeRegistry,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::TerminalRegistry,

			Name:"TerminalRegistry",

			Description:"Emit the Rust and TypeScript terminal registry projections from the Common terminal table.",

			Operation_Order:Some(20),

			Non_Operation:"",

			Enum_Order:22,

			Run:Run_TerminalRegistry,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::ValueConverters,

			Name:"ValueConverters",

			Description:"Emit the Rust wire converters and TypeScript upstream converters from the Common value-type conversion table.",

			Operation_Order:Some(21),

			Non_Operation:"",

			Enum_Order:23,

			Run:Run_ValueConverters,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::ObjectOwnership,

			Name:"ObjectOwnership",

			Description:"Emit the Rust and TypeScript per-object ownership projections from the Common object-ownership table.",

			Operation_Order:Some(22),

			Non_Operation:"",

			Enum_Order:24,

			Run:Run_ObjectOwnership,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::PathLayout,

			Name:"PathLayout",

			Description:"Emit the TypeScript path-layout projection from the Common path-layout table.",

			Operation_Order:Some(23),

			Non_Operation:"",

			Enum_Order:25,

			Run:Run_PathLayout,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::EnvironmentDescriptor,

			Name:"EnvironmentDescriptor",

			Description:"Emit the TypeScript environment-descriptor projection from the Common environment-descriptor schema and the Common path layout.",

			Operation_Order:Some(24),

			Non_Operation:"",

			Enum_Order:26,

			Run:Run_EnvironmentDescriptor,
		},
	];

	ROWS
}

/// Every `Gate::Derivation` outcome in harness order.
pub fn Derivation_Gates() -> &'static [Gate] {
	static ROWS:&[Gate] = &[
		Gate {
			Name:"FeatureMatrixCheck",

			Description:"FeatureMatrix::Derive::Fn succeeds and every structural invariant holds",

			Needs_Root:true,

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Derivation.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/FeatureMatrix",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/FeatureMatrix.rs",
				),
				Declare_File("Element/Maintain/FeatureMatrix/Source"),
				Declare_File("Element/Maintain/FeatureCore/Source"),
				Declare_File(
					"Element/Maintain/Configuration/Source/Build/Resolution/Profile_Descriptor",
				),
				Declare_File(
					"Element/Common/Configuration/Source/Domain/Profile",
				),
				Declare_File("Element/Mountain/Cargo.toml"),
				Declare_File("Element/Mountain/tauri.conf.json"),
				Declare_File(".config/land/generated/Profile_Descriptors.rs"),
			],

			Run:crate::Gate::Derivation::Feature_Matrix_Check,
		},
		Gate {
			Name:"FeatureCoreCheck",

			Description:"FeatureCore::Validate::Check reports no non-Ok invariant",

			Needs_Root:true,

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Derivation.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/FeatureCore",
				),
				Declare_File("Element/Maintain/FeatureCore/Source"),
				Declare_File(
					"Element/Maintain/Configuration/Source/FeatureCore.rs",
				),
				Declare_File(
					"Element/Common/Configuration/Source/Domain/Profile",
				),
				Declare_File("Element/Mountain/Cargo.toml"),
				Declare_File("Element/Mountain/tauri.conf.json"),
			],

			Run:crate::Gate::Derivation::Feature_Core_Check,
		},
		Gate {
			Name:"ConformanceGate",

			Description:"Reactor conformance rows consistency and fresh canonical certificate",

			Needs_Root:true,

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Derivation.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Derivation/Conformance.rs",
				),
				Declare_File(
					"Element/Mountain/Configuration/Source/IPC/ReactorConformance",
				),
				Declare_File("Substrate/Reactor/Source/Conformance"),
				Declare_Digest(
					"Target/Knowledge.redb#DerivedReactorConformanceCertificate",
				),
			],

			Run:crate::Gate::Derivation::Conformance_Gate,
		},
		Gate {
			Name:"FeatureConformanceGate",

			Description:"Feature x strategy x flavor conformance matrix invariants and freshness",

			Needs_Root:true,

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Derivation.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/FeatureConformance",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/FeatureConformance.rs",
				),
				Declare_File("Element/Maintain/FeatureCore/Source"),
			],

			Run:crate::Gate::Derivation::Feature_Conformance_Gate,
		},
		Gate {
			Name:"ReactorDescriptorsCheck",

			Description:"ReactorCommands/ReactorDomainCommands descriptor metadata derivation reports no Problems",

			Needs_Root:true,

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Derivation.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Derivation/ReactorDescriptors.rs",
				),
			],

			Run:crate::Gate::Derivation::Reactor_Descriptors_Check,
		},
		Gate {
			Name:"TestBuildContractCheck",

			Description:"Static upstream test-build contract derivation reports no Problems",

			Needs_Root:true,

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Derivation.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Derivation/TestBuild.rs",
				),
			],

			Run:crate::Gate::Derivation::Test_Build_Contract_Check,
		},
		Gate {
			Name:"LanguageAssociationsGate",

			Description:"Language-association tables and canonical certificate are fresh and valid",

			Needs_Root:true,

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Derivation.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/LanguageAssociations",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/LanguageAssociations.rs",
				),
				Declare_File(
					"Element/Maintain/LanguageAssociations/Source",
				),
			],

			Run:crate::LanguageAssociations::Gate::Check,
		},
		Gate {
			Name:"AssetTablesGate",

			Description:"Static asset MIME rows and localized theme tables are fresh and valid",

			Needs_Root:true,

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Derivation.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/AssetTables",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/AssetTables.rs",
				),
				Declare_File(
					"Element/Maintain/AssetTables/Source",
				),
			],

			Run:crate::AssetTables::Gate::Check,
		},
		Gate {
			Name:"CommandWireCheck",

			Description:"Typed command-wire module and certificate are fresh and valid",

			Needs_Root:true,

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Derivation.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/CommandWire",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/CommandWire.rs",
				),
			],

			Run:crate::CommandWire::Gate::Check,
		},
		Gate {
			Name:"DecisionPolicyCheck",

			Description:"Decision policy derivation and projections are fresh and valid",

			Needs_Root:true,

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Derivation.rs",
				),
				Declare_File(
					"Element/Maintain/DecisionPolicy/Source",
				),
				Declare_File(
					"Element/Maintain/DecisionPolicy/Source/Library.rs",
				),
				Declare_Digest("Target/Knowledge.redb#DerivedDecisionPolicy"),
			],

			Run: ::DecisionPolicy::Gate::Check,
		},
		Gate {
			Name:"StateAuthorityCheck",

			Description:"Single-authority state matrix projection is fresh",

			Needs_Root:true,

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Derivation.rs",
				),
				Declare_File(
					"Element/Maintain/StateAuthority/Source/Library.rs",
				),
				Declare_Digest("Target/Knowledge.redb#DerivedStateAuthority"),
			],

			Run: ::StateAuthority::Check,
		},
		Gate {
			Name:"BuildIntegralityCheck",

			Description:"The normal build graph reaches every registered producer, domain, gate and validator",

			Needs_Root:true,

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Derivation.rs",
				),
				Declare_File("Element/Maintain/Configuration/Source/Gate.rs"),
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Incremental.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Build/Driver/Integrality.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Registry.rs",
				),
				Declare_File("Element/Maintain/GeneratorRegistry/Source/Library.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Registry"),
			],

			Run:crate::Build::Driver::Integrality::Fn,
		},
		Gate {
			Name:"OwnershipMapCheck",

			Description:"Ownership::Check::Fn: every generated artifact has an owner/producer and declared consumers; no internal JSON remains; generated/bundle/package/database/cache sizes stay within relative ratchets or explicit allowances",

			Needs_Root:true,

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Derivation.rs",
				),
				Declare_File("Element/Maintain/Configuration/Source/Ownership"),
				Declare_File(
					"Element/Maintain/Configuration/Source/Ownership.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Ownership/SizeBaseline.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Registry.rs",
				),
				Declare_File("Element/Maintain/GeneratorRegistry/Source/Library.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Registry"),
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Bundle_DCE.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Silent_Failure.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Build/Driver/CLI/Size",
				),
				Declare_File(
					"Element/Maintain/WorkspaceTopology/Source",
				),
				Declare_File("Substrate/Hosted/Source/Cache/Shared.rs"),
				Declare_File("Substrate/Hosted/Source/Stage/Budget.rs"),
				Declare_Owner("Maintain"),
				Declare_Owner("Exchange"),
				Declare_Owner("Common"),
			],

			Run:crate::Ownership::Check::Fn,
		},
		Gate {
			Name:"BuildOrderCheck",

			Description:"Build::Order::Fn: producer/stage dependencies are acyclic and no new unowned generated input remains",

			Needs_Root:true,

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Derivation.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Build/Order.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Build/Order",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Registry.rs",
				),
				Declare_File("Element/Maintain/GeneratorRegistry/Source/Library.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Registry"),
			],

			Run:crate::Build::Order::Fn,
		},
		Gate {
			Name:"WorkspaceTopologyCheck",

			Description:"WorkspaceTopology::Check::Fn: package exports/dependencies, tsconfig paths, source aliases, Cargo members/workspace dependencies and crate edges match the topology projection",

			Needs_Root:true,

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Derivation.rs",
				),
				Declare_File(
					"Element/Maintain/WorkspaceTopology/Source",
				),
				Declare_File("Cargo.toml"),
				Declare_File("Element/Common/package.json"),
				Declare_File("Element/Wind/package.json"),
				Declare_File("Element/Sky/package.json"),
				Declare_File("Element/Cocoon/package.json"),
				Declare_File("Element/Rest/package.json"),
				Declare_File("Element/Worker/package.json"),
				Declare_File("Element/Echo/package.json"),
			],

			Run: ::WorkspaceTopology::Check::Fn,
		},
		Gate {
			Name:"ValidationHarnessCheck",

			Description:"The whole Validate registry runs through Validate::Run_Gated and reports no Error rows",

			Needs_Root:true,

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Derivation.rs",
				),
				Declare_File("Element/Maintain/Configuration/Source/Validate"),
				Declare_File("Element/Maintain/ValidateModel/Source"),
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Registry.rs",
				),
				Declare_File("Element/Maintain/GeneratorRegistry/Source/Library.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Registry"),
			],

			Run:crate::Gate::Derivation::Validation_Harness_Check,
		},
		Gate {
			Name:"PerformanceBudgetCheck",

			Description:"Portable relative performance budgets: catalog invariants hold and recorded traces show no meaningful regression",

			Needs_Root:true,

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Performance.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Performance",
				),
				Declare_File("Element/Maintain/PerformanceDocumentation/Source"),
				Declare_File("Element/Maintain/PerformanceCore/Source"),
				Declare_File("Substrate/Hosted/Source/Stage.rs"),
				Declare_File("Substrate/Hosted/Source/Stage/Budget.rs"),
			],

			Run:crate::Performance::Gate::Check,
		},
	];

	ROWS
}

/// Every `Validate::Registry::All` checker in execution order.
pub fn Validators() -> &'static [Validator] {
	static ROWS:&[Validator] = &[
		Validator {
			Name:"defines",

			Description:"Runtime build-define tables agree with their authored owners",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Defines.rs",
				),
				Declare_File(
					"Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs",
				),
				Declare_File("Element/Wind/Source/Configuration/Defines.ts"),
				Declare_File("Element/Wind/Source/Configuration/Route/Resolve"),
				Declare_File("Element/Sky/astro.config.ts"),
			],

			Run:crate::Validate::Check::Defines::Run,
		},
		Validator {
			Name:"tauri-config",

			Description:"Tauri configuration invariants",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Tauri_Config.rs",
				),
				Declare_File("Element/Mountain/tauri.conf.json"),
				Declare_File("Element/Mountain/tauri.conf.prod.json"),
				Declare_File("Element/Mountain/tauri.microsoftstore.conf.json"),
				Declare_File("Element/Mountain/Cargo.toml"),
				Declare_File(
					"Element/Mountain/Configuration/TauriSecurity.json",
				),
			],

			Run:crate::Validate::Check::Tauri_Config::Run,
		},
		Validator {
			Name:"dto-contracts",

			Description:"DTO wire-name, alias, optionality and certificate contract checks",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/DTO_Contracts.rs",
				),
				Declare_File("Element/Sky/Source/Generated/DTO"),
				Declare_File("Element/Common/TypeScript/Generated/Contract"),
				Declare_File(
					"Element/Common/Configuration/Source/Generated/Contract",
				),
				Declare_File("Element/Maintain/DeriveDTO/Source/DTO"),
				Declare_File("Element/Maintain/CodegenDTO/Source/Generator/DTO"),
				Declare_File(
					"Element/Maintain/CodegenDTO/Source/Derivation/DTO.rs",
				),
				Declare_File("Element/Maintain/CodegenContract/Source/Contract"),
				Declare_File("Element/Common/Configuration/Source/Contract"),
				Declare_File("Element/Mountain/Configuration/Source"),
			],

			Run:crate::Validate::Check::DTO_Contracts::Run,
		},
		Validator {
			Name:"runtime-ts",

			Description:"Generated runtime TypeScript parses and matches its owners",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Runtime_Ts.rs",
				),
				Declare_File("Cargo.toml"),
				Declare_File("Element/Mountain/Cargo.toml"),
				Declare_File("Element/Sky/package.json"),
				Declare_File("Element/Wind/package.json"),
				Declare_File("Element/Worker/package.json"),
				Declare_File("Element/Cocoon/package.json"),
				Declare_File("Element/Rest/package.json"),
				Declare_File("Element/Sky/Source"),
				Declare_File("Element/Wind/Source"),
				Declare_File("Element/Worker/Source"),
				Declare_File("Element/Cocoon/Source"),
				Declare_File("Element/Mountain/Configuration/Source"),
			],

			Run:crate::Validate::Check::Runtime_Ts::Run,
		},
		Validator {
			Name:"fact-keys",

			Description:"Derived fact key tables agree with protocol facts and Route.rs",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Fact_Derived_Keys.rs",
				),
				Declare_File(
					"Element/Mountain/Configuration/Generated/Fact/Keys.rs",
				),
				Declare_File(
					"Element/Mountain/Configuration/Generated/Fact/Keys.certificate.json",
				),
				Declare_File(
					"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/LanguageFeatures/Routing/Channels.rs",
				),
				Declare_Digest("Target/Knowledge.redb#Upstream.VSCodeProtocol"),
				Declare_Digest("Target/Knowledge.redb#Contract.Channel"),
			],

			Run:crate::Validate::Check::Fact_Derived_Keys::Run,
		},
		Validator {
			Name:"facts",

			Description:"Rest fact snapshot exists and is fresh",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Facts.rs",
				),
				Declare_File(
					"Element/Mountain/Configuration/Generated/ContributionRegistry.rs",
				),
				Declare_File(
					"Element/Mountain/Configuration/Generated/ConfigurationModel.rs",
				),
				Declare_File(
					"Element/Mountain/Configuration/Generated/Rest/Commands.rs",
				),
				Declare_File("Element/Sky/Source/Generated"),
				Declare_File(
					"Element/Rest/Configuration/Source/CLI/Run/Inspect/Fact",
				),
				Declare_Digest("Target/Knowledge.redb#Upstream.FactSnapshot"),
				Declare_Digest("Target/Knowledge.redb#Upstream.FactScan"),
				Declare_File("Element/Rest/Configuration/Source/Fact"),
			],

			Run:crate::Validate::Check::Facts::Run,
		},
		Validator {
			Name:"knowledge-dce",

			Description:"Knowledge DCE plan, certificate, state and route dispatch parity",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Knowledge_DCE_Parity.rs",
				),
				Declare_File(
					"Element/Wind/Source/Service/TauriMainProcessService/Tier/Generated/RouteDispatch.ts",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/KnowledgeDCE",
				),
				Declare_File("Element/Maintain/Generator/Source/KnowledgeDCE"),
				Declare_Digest("Target/Knowledge.redb#DerivedKnowledgeDCEPlan"),
				Declare_Digest(
					"Target/Knowledge.redb#DerivedKnowledgeDCEState",
				),
			],

			Run:crate::Validate::Check::Knowledge_DCE_Parity::Run,
		},
		Validator {
			Name:"shared-framework",

			Description:"Shared-framework hard rules and ratchet baselines",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Shared_Framework.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Validate/Baseline/shared-framework.json",
				),
				Declare_File("Element"),
				Declare_File("Substrate"),
				Declare_File("Documentation"),
				Declare_File("Cargo.toml"),
				Declare_File("package.json"),
			],

			Run:crate::Validate::Check::Shared_Framework::Run,
		},
		Validator {
			Name:"bundle-dce",

			Description:"Bundle DCE decisions agree with their owners",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Bundle_DCE.rs",
				),
				Declare_File("Element/Sky/Target/Static"),
				Declare_File("Element/Rest/Target/Static"),
			],

			Run:crate::Validate::Check::Bundle_DCE::Run,
		},
		Validator {
			Name:"derivations",

			Description:"Derivation catalog metadata, certificates and profile/feature matrix",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Derivations.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Validate/Derivations.json",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Derivation",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Registry.rs",
				),
				Declare_File("Element/Maintain/GeneratorRegistry/Source/Library.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Registry"),
				Declare_File("Element/Maintain/Configuration/Source/Codegen"),
				Declare_File("Element/Maintain/CodegenEngine/Source"),
				Declare_File("Element/Maintain/CodegenOutput/Source"),
				Declare_File("Element/Maintain/CodegenProduct/Source"),
				Declare_File("Element/Maintain/CodegenSync/Source"),
				Declare_File("Element/Maintain/CodegenContract/Source"),
				Declare_File("Element/Maintain/CodegenDTO/Source"),
				Declare_File("Element/Maintain/CodegenDTOModel/Source"),
				Declare_File("Element/Maintain/CodegenTier/Source"),
				Declare_File("Element/Maintain/CodegenTransport/Source"),
				Declare_File("Element/Maintain/CodegenDiagnosticRegistry/Source"),
				Declare_File("Element/Maintain/CodegenDirectoryFence/Source"),
				Declare_File("Element/Maintain/CodegenEndpoint/Source"),
				Declare_File("Element/Maintain/CodegenEnvironmentDescriptor/Source"),
				Declare_File("Element/Maintain/CodegenEnvironmentRegistry/Source"),
				Declare_File("Element/Maintain/CodegenIdentity/Source"),
				Declare_File("Element/Maintain/CodegenLanguageFeatureSurface/Source"),
				Declare_File("Element/Maintain/CodegenMainThreadProtocol/Source"),
				Declare_File("Element/Maintain/CodegenObjectOwnership/Source"),
				Declare_File("Element/Maintain/CodegenPathLayout/Source"),
				Declare_File("Element/Maintain/CodegenProtocol/Source"),
				Declare_File("Element/Maintain/CodegenReverse/Source"),
				Declare_File("Element/Maintain/CodegenServices/Source"),
				Declare_File("Element/Maintain/CodegenSkyBridgeAdapters/Source"),
				Declare_File("Element/Maintain/CodegenTransport/Source"),
				Declare_File("Element/Maintain/CodegenTerminalRegistry/Source"),
				Declare_File("Element/Maintain/CodegenURISchemeRegistry/Source"),
				Declare_File("Element/Maintain/CodegenValueConverters/Source"),
				Declare_File("Element/Maintain/FeatureCore/Source"),
				Declare_File("Element/Maintain/Knowledge/Source"),
				Declare_File("Element/Rest/Generated/Fact"),
				Declare_File(
					"Element/Rest/Configuration/Source/CLI/Run/Inspect/Fact/FactTable/Tree.rs",
				),
				Declare_File("Element/Mountain/Cargo.toml"),
				Declare_File(".config/land/generated/Profile_Descriptors.rs"),
				Declare_File(".config/land/generated/pairings.toml"),
				Declare_Digest(
					"Target/Knowledge.redb#DerivedGenerationRegistry",
				),
			],

			Run:crate::Validate::Check::Derivations::Run,
		},
		Validator {
			Name:"provenance",

			Description:"Generated-artifact provenance manifest digests are fresh and declared generated outputs (including directories, JSON certificates, TOML metadata, protocol and npm configuration outputs) carry no stale source/module paths, retired crate/module markers or template markers",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Provenance.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Provenance",
				),
				Declare_File("Element/Maintain/Generator/Source/Provenance"),
				Declare_File(
					"Element/Maintain/Configuration/Source/Registry.rs",
				),
				Declare_File("Element/Maintain/GeneratorRegistry/Source/Library.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Registry"),
				Declare_Owner("Maintain"),
				Declare_Owner("Exchange"),
				Declare_Owner("Common"),
				Declare_Digest("Target/Knowledge.redb#DerivedProvenanceLedger"),
			],

			Run:crate::Validate::Check::Provenance::Run,
		},
		Validator {
			Name:"tauri-surface",

			Description:"Tauri command/ACL/CSP/MIME surface and per-profile capabilities",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Tools/TauriSurface.rs",
				),
				Declare_File("Element/Mountain/tauri.conf.json"),
				Declare_File("Element/Mountain/permissions"),
				Declare_File("Element/Mountain/capabilities"),
				Declare_File(
					"Element/Mountain/Configuration/TauriSecurity.json",
				),
				Declare_File("Element/Mountain/Cargo.toml"),
				Declare_File("Element/Mountain/Configuration/Generated/Tauri"),
				Declare_File(".config/land/profiles.toml"),
				Declare_File(
					"Element/Maintain/CodegenTier/Source/Output/Tier/CargoFeatures.rs",
				),
				Declare_File(
					"Element/Maintain/CodegenTier/Source/Output/Tier/Table/Capabilities.rs",
				),
				Declare_File("Substrate/Hosted/Source/MIME/FromExtension.rs"),
				Declare_Digest("Target/Knowledge.redb#Upstream.TauriConfig"),
			],

			Run:crate::Validate::Registry::Tool_Tauri_Surface,
		},
		Validator {
			Name:"tauri-scripts",

			Description:"Embedded Tauri runtime scripts parse and carry no unresolved placeholders",

			Inputs:&[
				Declare_File(
					"Element/Maintain/ToolsCore/Source/TauriScripts.rs",
				),
				Declare_File("Dependency/Tauri/Dependency/Tauri"),
			],

			Run:crate::Validate::Registry::Tool_Tauri_Scripts,
		},
		Validator {
			Name:"tauri-global-api",

			Description:"Tauri global API stays lazy",

			Inputs:&[
				Declare_File(
					"Element/Maintain/ToolsCore/Source/TauriGlobalAPI.rs",
				),
				Declare_File("Element/Sky/Source"),
				Declare_File("Element/Wind/Source"),
				Declare_File("Element/Rest/Configuration/Source"),
				Declare_File("Element/Cocoon/Source"),
				Declare_File("Element/Common/Source"),
				Declare_File("Element/Worker/Source"),
				Declare_File("Element/Mountain/Configuration/Source"),
				Declare_File("Element/Maintain/Configuration/Source"),
				Declare_File(
					"Substrate/Store/Source/Interface/Host/Declaration/Template/Defaults_Decl.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/TauriConfigOverride.rs",
				),
				Declare_File(
					"Element/Mountain/Configuration/Source/Binary/Build/Builder/WindowBuild/TauriDiag.ts",
				),
				Declare_File("Dependency/Tauri/Dependency/Tauri"),
			],

			Run:crate::Validate::Registry::Tool_Tauri_Global_API,
		},
		Validator {
			Name:"tauri-patch-boundary",

			Description:"Vendored Tauri/Tao/Wry patch registry and helper wiring",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Tools/TauriPatchBoundary.rs",
				),
				Declare_File("Dependency/Tauri/Dependency/Tauri/crates"),
				Declare_File("Dependency/Tauri/Dependency/Wry/src"),
				Declare_File(
					"Dependency/Tauri/Dependency/PluginsWorkspace/plugins",
				),
				Declare_File("Element/Mountain"),
			],

			Run:crate::Validate::Registry::Tool_Tauri_Patch_Boundary,
		},
		Validator {
			Name:"build-config",

			Description:"Cargo/Tauri build configuration invariants",

			Inputs:&[
				Declare_File(
					"Element/Maintain/ToolsCore/Source/BuildConfig.rs",
				),
				Declare_File(".cargo/config.toml"),
				Declare_File("Cargo.toml"),
				Declare_File("Element/Mountain/Cargo.toml"),
				Declare_File("Element/Mountain/tauri.conf.json"),
				Declare_File(
					"Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/TauriConfigOverride.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/Execute.rs",
				),
			],

			Run:crate::Validate::Registry::Tool_Build_Configuration,
		},
		Validator {
			Name:"nls",

			Description:"NLS localization artifacts and typed projections are current",

			Inputs:&[
				Declare_File(
					"Element/Maintain/ToolsCore/Source/NLS.rs",
				),
				Declare_File("Element/Maintain/ToolsCore/Source/NLS"),
				Declare_File("Element/Rest/Target/Bundle"),
				Declare_File(
					"Dependency/Microsoft/Dependency/Editor/build/lib/i18n.ts",
				),
				Declare_File(
					"Dependency/Microsoft/Dependency/Editor/extensions/*/package.nls*.json",
				),
				Declare_File(
					"Element/Common/Configuration/Source/Workbench/Localization/LocaleLabels.rs",
				),
				Declare_File(
					"Element/Common/Configuration/Source/Generated/NLS",
				),
				Declare_File("Element/Sky/Source/Generated/NLS"),
			],

			Run:crate::Validate::Registry::Tool_NLS,
		},
		Validator {
			Name:"coverage-matrix",

			Description:"Derived coverage summary tables and the derived section 6 gap register",

			Inputs:&[
				Declare_File(
					"Element/Maintain/ToolsCore/Source/CoverageMatrix.rs",
				),
				Declare_File(
					"Element/Maintain/ToolsCore/Source/CoverageMatrix",
				),
				Declare_File(
					"Documentation/GitHub/VSCode-API-Coverage-Matrix.md",
				),
				Declare_Digest("Target/Knowledge.redb#Upstream.VSCodeAPI"),
				Declare_Digest("Target/Knowledge.redb#DerivedSurface"),
				Declare_Digest("Target/Knowledge.redb#DerivedProtocol"),
				Declare_Digest(
					"Target/Knowledge.redb#DerivedReactorConformanceCertificate",
				),
			],

			Run:crate::Validate::Registry::Tool_Coverage_Matrix,
		},
		Validator {
			Name:"service-graph",

			Description:"Static workbench DI, service bag and Tauri state graph",

			Inputs:&[
				Declare_File(
					"Element/Maintain/ServiceGraph/Source",
				),
				Declare_File(
					"Element/Sky/Source/Function/Sky/Bridge/Services.d.ts",
				),
				Declare_File("Element/Sky/Source"),
				Declare_File("Element/Wind/Source"),
				Declare_File("Element/Mountain/Configuration/Source"),
				Declare_File(
					"Element/Rest/Configuration/Source/Rewrite/Program/Payload/CELExposeAccessor.ts",
				),
				Declare_Digest("Target/Knowledge.redb#Contract.Service"),
				Declare_Digest("Target/Knowledge.redb#Contract.Schema"),
			],

			Run:crate::Validate::Registry::Service_Graph,
		},
		Validator {
			Name:"oxc-facade",

			Description:"OXC parser facade boundaries",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Oxc_Facade.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Validate/Baseline/oxc-facade.json",
				),
				Declare_File("Element"),
				Declare_File("Substrate"),
			],

			Run:crate::Validate::Check::Oxc_Facade::Run,
		},
		Validator {
			Name:"acronym-naming",

			Description:"Canonical acronym casing, full words and present-tense action names in first-party source and generator output",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Acronym_Naming.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Validate/Baseline/acronym-naming.json",
				),
				Declare_File("Element"),
				Declare_File("Substrate"),
				Declare_File("Container"),
				Declare_File("Script"),
				Declare_File("Require"),
				Declare_File("Documentation"),
			],

			Run:crate::Validate::Check::Acronym_Naming::Run,
		},
		Validator {
			Name:"dependency-graph",

			Description:"Dependency graph policy and layering",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Dependency_Graph.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Validate/Baseline/dependency-graph.json",
				),
				Declare_File("Cargo.toml"),
				Declare_File("Element"),
				Declare_File("Substrate"),
			],

			Run:crate::Validate::Check::Dependency_Graph::Run,
		},
		Validator {
			Name:"dependency-pins",

			Description:"Typed upstream/dependency pin manifest agrees with Cargo, package, pnpm, product and gitlink pins",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Dependency_Pins.rs",
				),
				Declare_File("Cargo.toml"),
				Declare_File("package.json"),
				Declare_File(".nvmrc"),
				Declare_File("Element/Rest/package.json"),
				Declare_File("pnpm-workspace.yaml"),
				Declare_File("pnpm-lock.yaml"),
				Declare_File(".gitmodules"),
				Declare_File(
					"Dependency/Microsoft/Dependency/Editor/product.json",
				),
				Declare_File(
					"Dependency/Microsoft/Dependency/Editor/package.json",
				),
				Declare_File("Dependency/Microsoft/Dependency/Editor/.nvmrc"),
				Declare_File(
					"Element/Maintain/Dependency/Source",
				),
			],

			Run:crate::Validate::Check::Dependency_Pins::Run,
		},
		Validator {
			Name:"test-applicability",

			Description:"Upstream test applicability overlay and owners",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Test_Applicability.rs",
				),
				Declare_File(
					"Element/Rest/Test/Upstream/Applicability/land.json",
				),
			],

			Run:crate::Validate::Check::Test_Applicability::Run,
		},
		Validator {
			Name:"inventory-drift",

			Description:"Authored inventory drift",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Inventory_Drift.rs",
				),
				Declare_File(
					"Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts",
				),
				Declare_File(
					"Element/Wind/Source/Transport/Generated/SurfaceDescriptor.ts",
				),
				Declare_File("Element/Sky/Source/Generated/Asset/Themes.ts"),
				Declare_File("Substrate/Hosted/Source/MIME/FromExtension.rs"),
				Declare_File(
					"Element/Mountain/Configuration/Generated/Asset/Tables.rs",
				),
				Declare_File(
					"Element/Maintain/Runtime/Source/Runtime/Walk/Skip",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Shell/Skip.rs",
				),
				Declare_File(
					"Element/Maintain/RunWatcher/Source/Skip.rs",
				),
				Declare_File(
					"Element/Exchange/Configuration/Source/Atlas/Skip.rs",
				),
				Declare_File(
					"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Swallow.rs",
				),
				Declare_Digest(
					"Target/Knowledge.redb#DerivedContributionRegistry",
				),
				Declare_Digest(
					"Target/Knowledge.redb#DerivedMainThreadProtocol",
				),
			],

			Run:crate::Validate::Check::Inventory_Drift::Run,
		},
		Validator {
			Name:"generator-scripts",

			Description:"No maintained generator or wrapper scripts under Element",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Generator_Scripts.rs",
				),
				Declare_File("Element/**/*.mjs"),
				Declare_File("Element/**/*.js"),
				Declare_File("Element/**/*.cjs"),
				Declare_File("Element/*.mjs"),
				Declare_File("Element/*.js"),
				Declare_File("Element/*.cjs"),
			],

			Run:crate::Validate::Check::Generator_Scripts::Run,
		},
		Validator {
			Name:"duplicate-guard",

			Description:"No local test guard or fixture-helper redefinitions where shared TestSupport owners fit",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Duplicate_Guard.rs",
				),
				Declare_File("Element/*/Test/**"),
				Declare_File("Substrate/*/Test/**"),
			],

			Run:crate::Validate::Check::Duplicate_Guard::Run,
		},
		Validator {
			Name:"json-boundary",

			Description:"JSON is only used at wire, fixture or report boundaries",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/JSON_Boundary.rs",
				),
				Declare_File(".config/land/generated"),
				Declare_File("Element/**/Generated/**"),
				Declare_File("Element/**/Generated"),
				Declare_File("Element/Maintain/Model"),
				Declare_File("Element/Maintain/Configuration/Validate"),
			],

			Run:crate::Validate::Check::JSON_Boundary::Run,
		},
		Validator {
			Name:"boundary-tokens",

			Description:"Protocol handlers decode JSON through the shared boundary runtime, not raw JSON.parse/serde_json",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Boundary_Tokens.rs",
				),
				Declare_File("Element/Cocoon/Source/Protocol/Reverse"),
				Declare_File("Element/Cocoon/Source/Protocol/Server"),
				Declare_File("Element/Cocoon/Source/Protocol/Relay"),
				Declare_File("Element/Cocoon/Source/Protocol/Drive"),
				Declare_File("Element/Cocoon/Source/Debug/Server"),
				Declare_File("Element/Cocoon/Source/Configuration"),
				Declare_File(
					"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Worker/Entry",
				),
				Declare_File("Element/Wind/Source/Service/gRPCChannelClient"),
				Declare_File("Element/Wind/Source/Transport/Codec"),
				Declare_File(
					"Element/Wind/Source/Service/MistWebSocketTransport",
				),
				Declare_File("Element/Sky/Source/Function/Sky/Bridge"),
				Declare_File("Element/Sky/Source/Function/RestBundle"),
				Declare_File(
					"Element/Rest/Configuration/Source/Rewrite/Polyfill",
				),
				Declare_File(
					"Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol",
				),
				Declare_File(
					"Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Handler",
				),
				Declare_File(
					"Element/Mountain/Configuration/Source/IPC/ChannelServer",
				),
				Declare_File(
					"Element/Mountain/Configuration/Source/IPC/TauriIPCServer",
				),
				Declare_File(
					"Element/Mountain/Configuration/Source/Vine/Server",
				),
			],

			Run:crate::Validate::Check::Boundary_Tokens::Run,
		},
		Validator {
			Name:"certificate-literals",

			Description:"Certificates are built and rendered through Hosted::Provenance::Emit, not literal builders",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Certificate_Literals.rs",
				),
				Declare_File("Element/Maintain/Configuration/Source/"),
				Declare_File("Element/Maintain/Derive/Source"),
				Declare_File("Element/Maintain/DeriveEditor/Source"),
				Declare_File("Element/Maintain/DeriveChannel/Source"),
				Declare_File("Element/Maintain/DeriveSkyChannel/Source"),
				Declare_File("Element/Maintain/DeriveHandler/Source"),
				Declare_File("Element/Maintain/DeriveDTO/Source"),
				Declare_File("Element/Maintain/DeriveReverse/Source"),
				Declare_File("Element/Maintain/DeriveTransport/Source"),
				Declare_File("Element/Maintain/DeriveImplementation/Source"),
				Declare_File("Element/Maintain/DeriveRun/Source"),
				Declare_File("Element/Maintain/DeriveFactKeys/Source"),
				Declare_File("Element/Maintain/DeriveDiscard/Source"),
				Declare_File("Element/Maintain/DeriveRuntime/Source"),
				Declare_File("Element/Maintain/DeriveTrack/Source"),
				Declare_File("Element/Maintain/Implementation/Source"),
				Declare_File("Element/Rest/Configuration/Source"),
				Declare_File("Element/Common/Configuration/Source"),
				Declare_File("Element/Exchange/Configuration/Source"),
				Declare_File("Element/Mountain/Configuration/Source"),
				Declare_File("Substrate/Store/Source"),
				Declare_File("Substrate/Hosted/Source"),
				Declare_File("Substrate/Eliminate/Source"),
			],

			Run:crate::Validate::Check::Certificate_Literals::Run,
		},
		Validator {
			Name:"silent-failure",

			Description:"No swallowed failures in first-party source",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Silent_Failure.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Validate/Baseline/silent-failure.json",
				),
				Declare_File("Element/Cocoon/Source"),
				Declare_File("Element/Wind/Source"),
				Declare_File("Element/Common/TypeScript"),
				Declare_File("Element/Sky/Source"),
				Declare_File("Substrate/Hosted/Source"),
				Declare_File("Substrate/Factory/Source"),
				Declare_File("Element/Mountain/Configuration/Source/IPC"),
				Declare_File("Element/Mountain/Configuration/Source/RPC"),
				Declare_File("Element/Mountain/Configuration/Source/Track"),
				Declare_File("Element/Mountain/Configuration/Source/RunTime"),
				Declare_File(
					"Element/Mountain/Configuration/Source/Environment/Transport",
				),
				Declare_File(
					"Element/Mountain/Configuration/Source/Environment/Interface",
				),
			],

			Run:crate::Validate::Check::Silent_Failure::Run,
		},
		Validator {
			Name:"main-thread-policy",

			Description:"MainThread protocol policy invariants",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/MainThreadPolicy.rs",
				),
				Declare_File(
					"Element/Maintain/CodegenMainThreadProtocol/Source/MainThreadProtocol",
				),
				Declare_Digest("Target/Knowledge.redb#Upstream.VSCodeProtocol"),
				Declare_Digest(
					"Target/Knowledge.redb#DerivedMainThreadProtocol",
				),
			],

			Run:crate::Validate::Check::MainThreadPolicy::Run,
		},
		Validator {
			Name:"ownership",

			Description:"Generated artifact ownership map, declared consumers, internal-JSON drift and relative size budgets/ratchets",

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Ownership"),
				Declare_File(
					"Element/Maintain/Configuration/Source/Ownership.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Ownership/SizeBaseline.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Registry.rs",
				),
				Declare_File("Element/Maintain/GeneratorRegistry/Source/Library.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Registry"),
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/JSON_Boundary.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Bundle_DCE.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Silent_Failure.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Build/Driver/CLI/Size",
				),
				Declare_File(
					"Element/Maintain/WorkspaceTopology/Source",
				),
				Declare_File("Substrate/Hosted/Source/Cache/Shared.rs"),
				Declare_File("Substrate/Hosted/Source/Stage/Budget.rs"),
				Declare_File(".config/land/generated"),
				Declare_Owner("Maintain"),
				Declare_Owner("Exchange"),
				Declare_Owner("Common"),
			],

			Run:crate::Ownership::Check::Validate,
		},
		Validator {
			Name:"build-order",

			Description:"Build-order producer/stage dependency graph: acyclic and no new unowned generated inputs",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Build/Order.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Build/Order",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Registry.rs",
				),
				Declare_File("Element/Maintain/GeneratorRegistry/Source/Library.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Registry"),
				Declare_File(".config/land/generated"),
			],

			Run:crate::Build::Order::Validate,
		},
		Validator {
			Name:"workspace-topology",

			Description:"Workspace topology projection: package exports/dependencies, tsconfig paths, source aliases, Cargo members/workspace dependencies and crate edges",

			Inputs:&[
				Declare_File(
					"Element/Maintain/WorkspaceTopology/Source",
				),
				Declare_File("Cargo.toml"),
				Declare_File("Element/*/package.json"),
				Declare_File("Element/*/Cargo.toml"),
				Declare_File("Substrate/*/Cargo.toml"),
				Declare_File("Element/Common/package.json"),
				Declare_File("Element/Wind/package.json"),
				Declare_File("Element/Sky/package.json"),
				Declare_File("Element/Cocoon/package.json"),
				Declare_File("Element/Rest/package.json"),
				Declare_File("Element/Worker/package.json"),
				Declare_File("Element/Echo/package.json"),
			],

			Run: ::WorkspaceTopology::Check::Validate,
		},
		Validator {
			Name:"environment-registry",

			Description:"Environment registry rows are unique and raw std::env::var/process.env reads stay ratcheted outside Hosted::Environment::Read and the generated EnvironmentRegistry/Reader.ts read/write helpers (the raw-read scan/baselines are owned by Build_Environment_Read_Check)",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Environment_Registry.rs",
				),
				Declare_File("Element"),
				Declare_File("Substrate"),
				Declare_File("Element/Mountain/Configuration/Source"),
				Declare_File("Element/Mountain/Configuration/Build.rs"),
			],

			Run:crate::Validate::Check::Environment_Registry::Run,
		},
		Validator {
			Name:"verification-matrix",

			Description:"Typed verification matrix: every invariant has a check, every probe has a negative control, and every registered validator and packaged conformance scenario is mapped",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/VerificationMatrix",
				),
				Declare_File("Element/Maintain/Configuration/Source/Gate.rs"),
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Checks.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Gate/Derivation.rs",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/VerificationMatrix.rs",
				),
				Declare_File(
					"Element/Maintain/VerificationMatrix/Source",
				),
				Declare_File(
					"Element/Maintain/Configuration/Source/Registry.rs",
				),
				Declare_File("Element/Maintain/GeneratorRegistry/Source/Library.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Registry"),
				Declare_File("Element/Maintain/Scenario/Source/Builtin.rs"),
				Declare_File("Element/Maintain/Scenario/Source/Definition"),
			],

			Run:crate::Validate::Check::Verification_Matrix::Run,
		},
		Validator {
			Name:"object-ownership",

			Description:"Per-object ownership family contract, runtime registries, generated projections and command-id uniqueness",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Object_Ownership.rs",
				),
				Declare_File(
					"Element/Maintain/CodegenObjectOwnership/Source/ObjectOwnership.rs",
				),
				Declare_File(
					"Element/Common/Configuration/Source/Generated/ObjectOwnership.rs",
				),
				Declare_File(
					"Element/Common/TypeScript/Generated/ObjectOwnership.ts",
				),
				Declare_File(
					"Element/Mountain/Configuration/Generated/Rest/Commands.rs",
				),
				Declare_File(
					"Element/Mountain/Configuration/Generated/ContributionRegistry.rs",
				),
				Declare_File(
					"Element/Common/Configuration/Source/ObjectOwnership",
				),
			],

			Run:crate::Validate::Check::Object_Ownership::Run,
		},
		Validator {
			Name:"readiness-literals",

			Description:"Readiness timeout/retry values come from the authored policy and raw polling timers are ratcheted",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Readiness_Literals.rs",
				),
				Declare_File(
					"Element/Common/TypeScript/Function/CoordinateReadiness.ts",
				),
				Declare_File("Element/Sky/Source/Function/Sky/Bridge"),
				Declare_File("Element/Sky/Source/Workbench/Boot/Function"),
				Declare_File(
					"Element/Cocoon/Source/Protocol/Relay/Function/Flow/Limits.ts",
				),
				Declare_File(
					"Element/Cocoon/Source/Protocol/Server/Function/ExtHost/DocumentRelayReadiness.ts",
				),
				Declare_File(
					"Element/Cocoon/Source/Telemetry/OTLPBridge/Function/CaptureSpan.ts",
				),
				Declare_File(
					"Element/Cocoon/Source/Protocol/Reverse/Language/Feature/Function/RetryMissingDocument.ts",
				),
				Declare_File(
					"Element/Cocoon/Source/Protocol/EditorFlow/Editor/Function/ResolveEditorIDForURI.ts",
				),
				Declare_File(
					"Element/Cocoon/Source/Protocol/Relay/Function/Transport/CreateRelay.ts",
				),
				Declare_File(
					"Element/Cocoon/Source/Protocol/ReverseDefaults/Function/WaitForExtensionHostStorageFlush.ts",
				),
				Declare_File(
					"Element/Cocoon/Source/Protocol/Server/Function/Notification/RelayNotificationToMountain.ts",
				),
				Declare_File(
					"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Main.ts",
				),
				Declare_File(
					"Element/Mountain/Configuration/Source/Binary/Host/DebugREPL/Forms",
				),
				Declare_File(
					"Element/Mountain/Configuration/Source/Environment/Transport/IPCProvider/ReactorBestEffort/Config.rs",
				),
				Declare_File(
					"Element/Mountain/Configuration/Source/Environment/Workspace/SearchProvider/Helpers/SearchLane.rs",
				),
			],

			Run:crate::Validate::Check::Readiness_Literals::Run,
		},
		Validator {
			Name:"port-channel-literals",

			Description:"Fixed endpoint ports and canonical channel wires come from generated owners, not raw literals",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Port_Channel_Literals.rs",
				),
				Declare_File("Element"),
				Declare_File("Substrate"),
				Declare_File(
					"Element/Common/Configuration/Source/Endpoint/Table.rs",
				),
				Declare_File(
					"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",
				),
				Declare_File(
					"Element/Common/Configuration/Source/Workbench/IPC/SkyEvent.rs",
				),
				Declare_File("Element/Wind/Source/IPC/Channel.ts"),
				Declare_File("Element/Wind/Source/IPC/Channel.Constants.ts"),
				Declare_File("Element/Wind/Source/IPC/Channel.Table.ts"),
				Declare_File("Element/Wind/Source/IPC/SkyEvent.ts"),
			],

			Run:crate::Validate::Check::Port_Channel_Literals::Run,
		},
		Validator {
			Name:"duplicate-identity",

			Description:"Provider-registration, ownership, channel and static DOM identity tables carry one row per key",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Duplicate_Identity.rs",
				),
				Declare_File(
					"Element/Maintain/CodegenObjectOwnership/Source/ObjectOwnership.rs",
				),
				Declare_File(
					"Element/Maintain/CodegenSkyBridgeAdapters/Source/SkyBridgeAdapters.rs",
				),
				Declare_File("Element/Maintain/CodegenSync/Source/Sync.rs"),
				Declare_File(
					"Element/Common/TypeScript/Generated/ProviderRegistration/ProviderRegistration.ts",
				),
				Declare_File(
					"Element/Common/TypeScript/Generated/ObjectOwnership.ts",
				),
				Declare_File("Element/Wind/Source/IPC/Channel.Table.ts"),
				Declare_File("Element/Wind/Source/IPC/SkyEvent.ts"),
				Declare_File(
					"Element/Sky/Source/Function/Generated/SkyChannels.ts",
				),
				Declare_File(
					"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters",
				),
				Declare_File(
					"Element/Common/Configuration/Source/Provider/Registration.rs",
				),
				Declare_File("Element/Common/Configuration/Source/Provider"),
				Declare_File("Element/Sky/Source/**/*.astro"),
				Declare_File("Element/Sky/Source/*.astro"),
			],

			Run:crate::Validate::Check::Duplicate_Identity::Run,
		},
		Validator {
			Name:"doc-links",

			Description:"Authored Markdown generated-path references resolve to existing or declared artifacts",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Doc_Links.rs",
				),
				Declare_File("*.md"),
				Declare_File("Documentation/*.md"),
				Declare_File("Documentation/**/*.md"),
				Declare_File("Element/*.md"),
				Declare_File("Element/**/*.md"),
				Declare_File("Substrate/*.md"),
				Declare_File("Substrate/**/*.md"),
				Declare_File("Element/**/Generated/**"),
				Declare_File(".config/land/generated"),
				Declare_File(
					"Element/Maintain/Configuration/Source/Registry.rs",
				),
				Declare_File("Element/Maintain/GeneratorRegistry/Source/Library.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Registry"),
			],

			Run:crate::Validate::Check::Doc_Links::Run,
		},
		Validator {
			Name:"session-scope",

			Description:"Module-level mutable maps in bridge/relay paths are registered session state or ratcheted legacy rows",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Session_Scope.rs",
				),
				Declare_File("Element/Cocoon/Source/Protocol/Relay"),
				Declare_File("Element/Cocoon/Source/Protocol/Server"),
				Declare_File("Element/Cocoon/Source/Protocol/EditorFlow"),
				Declare_File("Element/Cocoon/Source/Protocol/Ownership"),
				Declare_File("Element/Wind/Source/Function/MessagePort"),
				Declare_File("Element/Wind/Source/FileSystem/Implementation"),
				Declare_File("Element/Sky/Source/Function/Sky/Bridge"),
				Declare_File(
					"Element/Mountain/Configuration/Source/Environment/Runtime/TerminalProvider",
				),
				Declare_File(
					"Element/Mountain/Configuration/Source/Environment/Transport/StorageProvider",
				),
				Declare_File(
					"Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState",
				),
				Declare_File(
					"Element/Mountain/Configuration/Source/ProcessManagement/CocoonManagement",
				),
				Declare_File("Substrate/Hosted/Source/SessionScope.rs"),
				Declare_File(
					"Element/Common/TypeScript/Function/SessionScope.ts",
				),
			],

			Run:crate::Validate::Check::Session_Scope::Run,
		},
		Validator {
			Name:"execution-spawn",

			Description:"Raw spawn, runtime, pool and process construction live in Hosted::Execution, not per-Element sites",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Execution_Spawn.rs",
				),
				Declare_File("Element"),
				Declare_File("Substrate"),
			],

			Run:crate::Validate::Check::Execution_Spawn::Run,
		},
		Validator {
			Name:"reload-lifecycle",

			Description:"Reload and restart flows use the ordered lifecycle owner phases",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Reload_Lifecycle.rs",
				),
				Declare_File(
					"Element/Mountain/Configuration/Source/RunTime/Lifecycle",
				),
				Declare_File(
					"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/ExtensionHost/StarterKill.rs",
				),
				Declare_File(
					"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/NativeHost/Host/Process/Relaunch.rs",
				),
				Declare_File(
					"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Editor/Workspaces/EnterWorkSpace.rs",
				),
				Declare_File(
					"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/ExtensionHost/DebugServiceReload/Dispatch/Fn.rs",
				),
			],

			Run:crate::Validate::Check::Reload_Lifecycle::Run,
		},
		Validator {
			Name:"bbtree-adoption",

			Description:"First-party stateful and derived collections use bbtree BBTreeMap/BBTreeSet instead of std BTreeMap/BTreeSet/HashMap/HashSet (documented exceptions only), and generated templates and generated Rust outputs emit bbtree maps",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/BBTree_Adoption.rs",
				),
				Declare_File("Substrate"),
				Declare_File("Element"),
				Declare_File("Container"),
			],

			Run:crate::Validate::Check::BBTree_Adoption::Run,
		},
		Validator {
			Name:"whole-file-read",
	
			Description:"Whole-file reads in Element and Substrate Source do not feed pure hash, compare or copy paths (streaming owners only; contract-required APIs allowlisted with reasons)",
	
			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Whole_File_Read.rs",
				),
				Declare_File("Substrate"),
				Declare_File("Element"),
			],
	
			Run:crate::Validate::Check::Whole_File_Read::Run,
		},
		Validator {
			Name:"surface-descriptor",

			Description:"Canonical SurfaceDescriptor rows: every typed VS Code surface member has one row with owner, codec, policy, provenance, state and verification; generated projections are fresh; no hand-written Rust bridge struct exists outside Common::Surface::Runtime",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Surface_Descriptor.rs",
				),
				Declare_File("Element/Common/Configuration/Source/Surface.rs"),
				Declare_File("Element/Common/Configuration/Source/Surface"),
				Declare_File(
					"Element/Maintain/DeriveTransport/Source/Transport/Project/SurfaceDescriptor.rs",
				),
				Declare_File(
					"Element/Maintain/CodegenTransport/Source/Output/Transport/Fn.rs",
				),
				Declare_File(
					"Element/Mountain/Configuration/Generated/Transport/SurfaceDescriptor.rs",
				),
				Declare_File(
					"Element/Wind/Source/Transport/Generated/SurfaceDescriptor.ts",
				),
			],

			Run:crate::Validate::Check::Surface_Descriptor::Run,
		},
		Validator {
			Name:"surface-capability",

			Description:"Routed capability attribution over SurfaceDescriptor rows: every Common::IPC::Channel::Route::Tier routed IPC/handler/surface member carries the derived capability, tier default, OwnerGate/Tier guard, Rust host owner/implementation/state and concrete tests/derived source anchors, with one Service row per routed capability",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Surface_Capability.rs",
				),
				Declare_File(
					"Element/Maintain/DeriveTransport/Source/Transport/Project/SurfaceDescriptor.rs",
				),
				Declare_File(
					"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Tier.rs",
				),
				Declare_File("Element/Maintain/FeatureCore/Source/Service.rs"),
				Declare_File("Element/Maintain/FeatureCore/Source/Registry.rs"),
			],

			Run:crate::Validate::Check::Surface_Capability::Run,
		},
		Validator {
			Name:"hand-defined",

			Description:"No new hand-defined fact tables in VS Code fact domains: existing authored or pending-migration tables are owned baseline exceptions with a derived-source replacement; stale exceptions warn",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Hand_Defined.rs",
				),
				Declare_File("Element/Maintain/FeatureCore/Source"),
				Declare_File("Element/Maintain/DecisionPolicy/Source"),
				Declare_File("Element/Maintain/DeriveHandler/Source"),
				Declare_File(
					"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route",
				),
				Declare_File("Element/Common/Configuration/Source/Provider"),
				Declare_File("Element/Common/Configuration/Source/ObjectOwnership"),
				Declare_File(
					"Element/Common/Configuration/Source/Surface/Closure/Conform.rs",
				),
			],

			Run:crate::Validate::Check::Hand_Defined::Run,
		},
		Validator {
			Name:"shape-exhaustiveness",

			Description:"Every canonical VS Code shape family (TS declarations, MainThread shapes, transport entries/channels, EffectClaims, providers, objects, context keys, FeatureGraph build/profile rows, Surface rows, Swallow policy, contributions, upstream version) maps to a SurfaceDescriptor row; missing/extra/unrepresented shapes and Missing/Stub implementations fail closed",

			Inputs:&[
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Shape_Exhaustiveness.rs",
				),
				Declare_File("Element/Common/Configuration/Source/Surface.rs"),
				Declare_File("Element/Common/Configuration/Source/Surface"),
				Declare_File(
					"Element/Maintain/DeriveTransport/Source/Transport/Project/SurfaceDescriptor.rs",
				),
				Declare_File(
					"Element/Maintain/CodegenTransport/Source/Output/Transport/Fn.rs",
				),
				Declare_File(
					"Element/Mountain/Configuration/Generated/Transport/SurfaceDescriptor.rs",
				),
				Declare_File(
					"Element/Wind/Source/Transport/Generated/SurfaceDescriptor.ts",
				),
			],

			Run:crate::Validate::Check::Shape_Exhaustiveness::Run,
		},
	];

	ROWS
}

/// Codegen operations in build order as `(name, operation)` pairs.
pub fn Codegen_Operations()
-> Vec<(&'static str, crate::Codegen::Engine::Verb::Enum)> {
	let mut Rows:Vec<&'static Codegen_Verb> = Codegen_Verbs()
		.iter()
		.filter(|Each| Each.Operation_Order.is_some())
		.collect();

	Rows.sort_by_key(|Each| Each.Operation_Order.unwrap_or(u8::MAX));

	Rows.into_iter().map(|Each| (Each.Name, Each.Enum)).collect()
}

/// Look up a codegen verb by enum variant.
pub fn Find_Codegen(
	Operation:crate::Codegen::Engine::Verb::Enum,
) -> Option<&'static Codegen_Verb> {
	Codegen_Verbs().iter().find(|Each| Each.Enum == Operation)
}

/// Generator ledger id owned by a codegen verb, derived from the single
/// authored `GeneratorRegistry::Generators()` `Verb` link; empty when no
/// generator row owns the verb.
pub fn Ledger_ID(Verb:&Codegen_Verb) -> &'static str {
	Generators()
		.iter()
		.find(|Each| {
			Each.Verb == Verb.Name
				&& Each.ID.strip_prefix("Maintain.Codegen.") == Some(Verb.Name)
		})
		.map(|Each| Each.ID)
		.unwrap_or("")
}

/// Codegen help rows: every verb spelling with its registry description in
/// enum order. `Codegen::Engine::Verb::Enum` doc comments must equal these.
pub fn Codegen_Help() -> Vec<(&'static str, &'static str)> {
	let mut Rows:Vec<&'static Codegen_Verb> = Codegen_Verbs().iter().collect();

	Rows.sort_by_key(|Each| Each.Enum_Order);

	Rows.into_iter().map(|Each| (Each.Name, Each.Description)).collect()
}

fn Push(
	Findings:&mut Vec<Finding>,

	Code:&'static str,

	Message:String,

	Subject:Option<&'static str>,
) {
	Findings.push(Finding::New(
		"Registry",
		Severity::Error,
		Code,
		Message,
		Subject,
	));
}

fn Compare_Generator(
	Findings:&mut Vec<Finding>,

	Recorded:&crate::Registry::Ledger::Row::Struct,

	Expected:&Generator,

	Row_ID:&'static str,
) {
	for (Field, Expected_Value, Actual_Value) in [
		("ID", Expected.ID.to_string(), Recorded.ID.clone()),
		("Owner", Expected.Owner.to_string(), Recorded.Owner.clone()),
		("Producer", Expected.Producer.to_string(), Recorded.Producer.clone()),
		("Source", Expected.Source.to_string(), Recorded.Source.clone()),
		("Version", Expected.Version.to_string(), Recorded.Version.clone()),
		("Schema", Expected.Schema.to_string(), Recorded.Schema.clone()),
		(
			"Certificate",
			Expected.Certificate.to_string(),
			Recorded.Certificate.clone(),
		),
		(
			"CertificatePolicy",
			Expected.Certificate_Policy.to_string(),
			Recorded.CertificatePolicy.clone(),
		),
		("Regen", Expected.Regen.to_string(), Recorded.Regen.clone()),
		("Policy", Expected.Policy.to_string(), Recorded.Policy.clone()),
		("Status", Expected.Status.to_string(), Recorded.Status.clone()),
		("Model", Expected.Model.to_string(), Recorded.Model.clone()),
		("Inputs", Expected.Inputs.join(", "), Recorded.Inputs.join(", ")),
		("Outputs", Expected.Outputs.join(", "), Recorded.Outputs.join(", ")),
		("Renderer", Expected.Renderer.to_string(), Recorded.Renderer.clone()),
		("Effect", Expected.Effect.to_string(), Recorded.Effect.clone()),
		("Gate", Expected.Gate.to_string(), Recorded.Gate.clone()),
	] {
		if Actual_Value != Expected_Value {
			Push(
				Findings,
				"LedgerRowDrift",
				format!(
					"row `{Row_ID}` field `{Field}`: registry `{Expected_Value}` != ledger `{Actual_Value}`"
				),
				Some(Row_ID),
			);
		}
	}
}

fn Compare_Artifact(
	Findings:&mut Vec<Finding>,

	Recorded:&crate::Registry::Ledger::Artifact::Struct,

	Expected:&Ledger_Row,

	Row_ID:&'static str,
) {
	for (Field, Expected_Value, Actual_Value) in [
		("ID", Expected.ID.to_string(), Recorded.ID.clone()),
		("Domain", Expected.Domain.to_string(), Recorded.Domain.clone()),
		("Producer", Expected.Producer.to_string(), Recorded.Producer.clone()),
		("Source", Expected.Source.to_string(), Recorded.Source.clone()),
		("Version", Expected.Version.to_string(), Recorded.Version.clone()),
		("Schema", Expected.Schema.to_string(), Recorded.Schema.clone()),
		(
			"Certificate",
			Expected.Certificate.to_string(),
			Recorded.Certificate.clone(),
		),
		(
			"CertificatePolicy",
			Expected.Certificate_Policy.to_string(),
			Recorded.CertificatePolicy.clone(),
		),
		("Regen", Expected.Regen.to_string(), Recorded.Regen.clone()),
		("Policy", Expected.Policy.to_string(), Recorded.Policy.clone()),
		("Gate", Expected.Gate.to_string(), Recorded.Gate.clone()),
		("Inputs", Expected.Inputs.join(", "), Recorded.Inputs.join(", ")),
		("Outputs", Expected.Outputs.join(", "), Recorded.Outputs.join(", ")),
	] {
		if Actual_Value != Expected_Value {
			Push(
				Findings,
				"LedgerRowDrift",
				format!(
					"row `{Row_ID}` field `{Field}`: registry `{Expected_Value}` != ledger `{Actual_Value}`"
				),
				Some(Row_ID),
			);
		}
	}
}

/// Strict drift check over published `DerivedGenerationRegistry` rows: every
/// registry generator, derivation and declared artifact row must exist once
/// with every field equal, no extra row may exist, and the header and non-row
/// sections must equal the typed registry tables. Read-only.
pub fn Ledger_Findings_From(Rows:&[Store::Derived::Row::Type]) -> Vec<Finding> {
	let mut Findings:Vec<Finding> = Vec::new();

	let Ledger = crate::Registry::Projection::From_Rows(Rows);

	if Ledger.Schema != Generation_Schema {
		Push(
			&mut Findings,
			"LedgerSectionDrift",
			String::from(
				"generation ledger section `Schema` differs from \
				 Registry::Generation_Schema",
			),
			None,
		);
	}

	if Ledger.Owners != {
		let Eliminated:Vec<crate::Registry::Ledger::Owner::Struct> = Owners()
			.iter()
			.map(|Row| {
				crate::Registry::Ledger::Owner::Struct {
					Name:Row.Name.to_string(),

					Root:Row.Root.to_string(),

					Provides:Row
						.Provides
						.iter()
						.map(|Each| (*Each).to_string())
						.collect(),
				}
			})
			.collect();

		Eliminated
	} {
		Push(
			&mut Findings,
			"LedgerSectionDrift",
			String::from(
				"generation ledger section `Owners` differs from \
				 Registry::Owners()",
			),
			None,
		);
	}

	if Ledger.Findings != {
		let Eliminated:Vec<crate::Registry::Ledger::Finding::Struct> =
			::GeneratorRegistry::Findings()
				.iter()
				.map(|Row| {
					crate::Registry::Ledger::Finding::Struct {
						ID:Row.ID.to_string(),

						Mode:Row.Mode.to_string(),

						Detail:Row.Detail.to_string(),

						Writers:Row
							.Writers
							.iter()
							.map(|Each| (*Each).to_string())
							.collect(),
					}
				})
				.collect();

		Eliminated
	} {
		Push(
			&mut Findings,
			"LedgerSectionDrift",
			String::from(
				"generation ledger section `Findings` differs from \
				 Registry::Findings()",
			),
			None,
		);
	}

	if Ledger.Overlaps != {
		let Eliminated:Vec<String> =
			Overlaps().iter().map(|Each| (*Each).to_string()).collect();

		Eliminated
	} {
		Push(
			&mut Findings,
			"LedgerSectionDrift",
			String::from(
				"generation ledger section `Overlaps` differs from \
				 Registry::Overlaps()",
			),
			None,
		);
	}

	if Ledger.SpliceAllow != {
		let Eliminated:Vec<String> =
			Splice_Allow().iter().map(|Each| (*Each).to_string()).collect();

		Eliminated
	} {
		Push(
			&mut Findings,
			"LedgerSectionDrift",
			String::from(
				"generation ledger section `SpliceAllow` differs from \
				 Registry::Splice_Allow()",
			),
			None,
		);
	}

	if Ledger.Generators.is_empty() && Ledger.Artifacts.is_empty() {
		Push(
			&mut Findings,
			"LedgerArtifactsMissing",
			String::from(
				"generation ledger has no Generators or Artifacts rows",
			),
			None,
		);

		return Findings;
	}

	let mut Expected_Generators:Vec<String> = Vec::new();

	for Row in Generators() {
		Expected_Generators.push(Row.ID.to_string());

		let Matches:Vec<&crate::Registry::Ledger::Row::Struct> = Ledger
			.Generators
			.iter()
			.filter(|Value| Value.ID == Row.ID)
			.collect();

		match Matches.len() {
			0 => {
				Push(
					&mut Findings,
					"LedgerRowMissing",
					format!(
						"generation ledger Generators has no row for registry generator `{}`",
						Row.ID
					),
					Some(Row.ID),
				)
			},

			1 => Compare_Generator(&mut Findings, Matches[0], Row, Row.ID),

			Count => {
				Push(
					&mut Findings,
					"LedgerRowDuplicate",
					format!(
						"generation ledger declares generator `{}` {Count} times; registry requires exactly one row",
						Row.ID
					),
					Some(Row.ID),
				)
			},
		}
	}

	for Value in &Ledger.Generators {
		if !Expected_Generators.iter().any(|Each| Each == &Value.ID) {
			Push(
				&mut Findings,
				"LedgerRowUnexpected",
				format!(
					"generation ledger Generators row `{}` is not declared in Registry::Generators()",
					Value.ID
				),
				None,
			);
		}
	}

	let mut Expected_Artifacts:Vec<String> = Vec::new();

	for Row in Derivations() {
		if Row.Section == Section::Generators {
			// The ledger row is the single authored `Generators()` row,
			// already checked above; ensure the derivation names one.
			if !Expected_Generators.iter().any(|Each| Each == &Row.ID) {
				Push(
					&mut Findings,
					"LedgerRowMissing",
					format!(
						"generation ledger Generators has no row for catalog domain `{}` (ledger id `{}`)",
						Row.ID, Row.ID
					),
					Some(Row.ID),
				);
			}

			continue;
		}

		Expected_Artifacts.push(Row.Ledger.ID.to_string());

		let Matches:Vec<&crate::Registry::Ledger::Artifact::Struct> = Ledger
			.Artifacts
			.iter()
			.filter(|Value| Value.ID == Row.Ledger.ID)
			.collect();

		match Matches.len() {
			0 => {
				Push(
					&mut Findings,
					"LedgerRowMissing",
					format!(
						"generation ledger Artifacts has no row for catalog domain `{}` (ledger id `{}`)",
						Row.ID, Row.Ledger.ID
					),
					Some(Row.ID),
				)
			},

			1 => {
				Compare_Artifact(
					&mut Findings,
					Matches[0],
					&Row.Ledger,
					Row.Ledger.ID,
				)
			},

			Count => {
				Push(
					&mut Findings,
					"LedgerRowDuplicate",
					format!(
						"generation ledger declares `{}` {Count} times; catalog domain `{}` requires exactly one row",
						Row.Ledger.ID, Row.ID
					),
					Some(Row.ID),
				)
			},
		}
	}

	for Each in Other_Artifacts() {
		Expected_Artifacts.push(Each.Ledger.ID.to_string());

		let Matches:Vec<&crate::Registry::Ledger::Artifact::Struct> = Ledger
			.Artifacts
			.iter()
			.filter(|Value| Value.ID == Each.Ledger.ID)
			.collect();

		match Matches.len() {
			0 => {
				Push(
					&mut Findings,
					"LedgerRowMissing",
					format!(
						"generation ledger Artifacts has no row for declared artifact `{}`",
						Each.Ledger.ID
					),
					Some(Each.Ledger.ID),
				)
			},

			1 => {
				Compare_Artifact(
					&mut Findings,
					Matches[0],
					&Each.Ledger,
					Each.Ledger.ID,
				)
			},

			Count => {
				Push(
					&mut Findings,
					"LedgerRowDuplicate",
					format!(
						"generation ledger declares `{}` {Count} times; registry requires exactly one row",
						Each.Ledger.ID
					),
					Some(Each.Ledger.ID),
				)
			},
		}
	}

	for Value in &Ledger.Artifacts {
		if !Expected_Artifacts.iter().any(|Each| Each == &Value.ID) {
			Push(
				&mut Findings,
				"LedgerRowUnexpected",
				format!(
					"generation ledger Artifacts row `{}` is not declared in the registry",
					Value.ID
				),
				None,
			);
		}
	}

	Findings
}

/// Strict drift check over the published `DerivedGenerationRegistry` rows in
/// `Target/Knowledge.redb`; missing rows name the build/provenance command
/// that publishes them. Read-only.
pub fn Ledger_Findings(Root:&Path) -> Vec<Finding> {
	let mut Findings:Vec<Finding> = Vec::new();

	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	if !Store_Path.is_file() {
		Push(
			&mut Findings,
			"LedgerRowsMissing",
			format!(
				"generation registry rows {} are missing; publish them with \
				 `Maintain Build` or `Maintain Provenance`",
				Store_Path.display()
			),
			None,
		);

		return Findings;
	}

	let Rows = match Store::Derived::Read::Fn(
		&Store_Path,
		Store::Derived::Kind::Enum::GenerationRegistry,
	) {
		Ok(Rows) => Rows,

		Err(Why) => {
			Push(
				&mut Findings,
				"LedgerRowsMissing",
				format!(
					"generation registry rows {}: {Why}; publish them with \
					 `Maintain Build` or `Maintain Provenance`",
					Store_Path.display()
				),
				None,
			);

			return Findings;
		},
	};

	if Rows.is_empty() {
		Push(
			&mut Findings,
			"LedgerRowsMissing",
			format!(
				"generation registry rows {} are empty; publish them with \
				 `Maintain Build` or `Maintain Provenance`",
				Store_Path.display()
			),
			None,
		);

		return Findings;
	}

	Ledger_Findings_From(&Rows)
}

/// Structural and cross-table validation of the registry.
pub fn Validate() -> Vec<Finding> {
	let mut Findings:Vec<Finding> = Vec::new();

	let mut Seen_Generators:BBTreeSet<&'static str> = BBTreeSet::new();

	for Row in Generators() {
		for (Field, Value) in [
			("ID", Row.ID),
			("Owner", Row.Owner),
			("Producer", Row.Producer),
			("Source", Row.Source),
			("Version", Row.Version),
			("Schema", Row.Schema),
			("Regen", Row.Regen),
			("Policy", Row.Policy),
			("Status", Row.Status),
			("Model", Row.Model),
			("Renderer", Row.Renderer),
			("Effect", Row.Effect),
			("Gate", Row.Gate),
			("CertificatePolicy", Row.Certificate_Policy),
		] {
			if Value.is_empty() {
				Push(
					&mut Findings,
					"EmptyGeneratorField",
					format!("generator `{}` field {Field} is empty", Row.ID),
					Some(Row.ID),
				);
			}
		}

		if Row.Inputs.is_empty() {
			Push(
				&mut Findings,
				"EmptyGeneratorInputs",
				format!("generator `{}` declares no inputs", Row.ID),
				Some(Row.ID),
			);
		}

		let Outputs:Vec<String> =
			Row.Outputs.iter().map(|Each| (*Each).to_string()).collect();

		let Expected =
			::Generator::Provenance::Contract::Expected_Certificate_Policy(
				&Outputs,
				Row.Certificate,
				Row.Gate,
			);

		if !::Generator::Provenance::Contract::Certificate_Policy_Allowed(
			Row.Certificate_Policy,
		) {
			Push(
				&mut Findings,
				"UnknownCertificatePolicy",
				format!(
					"generator `{}` CertificatePolicy `{}` is not Canonical, \
					 GateOnly or DirectiveOnly",
					Row.ID, Row.Certificate_Policy
				),
				Some(Row.ID),
			);
		} else if !Expected.is_empty() && Row.Certificate_Policy != Expected {
			Push(
				&mut Findings,
				"CertificatePolicyMismatch",
				format!(
					"generator `{}` CertificatePolicy `{}` does not match its \
					 outputs, certificate and gate (expected `{Expected}`)",
					Row.ID, Row.Certificate_Policy
				),
				Some(Row.ID),
			);
		}

		if !Seen_Generators.insert(Row.ID) {
			Push(
				&mut Findings,
				"DuplicateGeneratorID",
				format!("generator `{}` is registered more than once", Row.ID),
				Some(Row.ID),
			);
		}

		if Row.ID.starts_with("Maintain.Codegen.") && Row.Verb.is_empty() {
			Push(
				&mut Findings,
				"CodegenGeneratorWithoutVerb",
				format!(
					"codegen generator `{}` does not name its `Codegen_Verbs` spelling",
					Row.ID
				),
				Some(Row.ID),
			);
		}

		if !Row.Verb.is_empty() {
			match Codegen_Verbs().iter().find(|Each| Each.Name == Row.Verb) {
				None => {
					Push(
						&mut Findings,
						"UnknownGeneratorVerb",
						format!(
							"generator `{}` names codegen verb `{}` which is not registered",
							Row.ID, Row.Verb
						),
						Some(Row.ID),
					)
				},

				Some(Verb) => {
					if Ledger_ID(Verb) != Row.ID {
						Push(
							&mut Findings,
							"GeneratorVerbLedgerMismatch",
							format!(
								"generator `{}` verb `{}` owns ledger id `{}`",
								Row.ID,
								Row.Verb,
								Ledger_ID(Verb)
							),
							Some(Row.ID),
						);
					}

					if Verb.Operation_Order.is_none() {
						Push(
							&mut Findings,
							"GeneratorVerbNotOperation",
							format!(
								"generator `{}` names non-operation verb `{}`",
								Row.ID, Row.Verb
							),
							Some(Row.ID),
						);
					}
				},
			}
		}
	}

	let mut Seen_Derivations:BBTreeSet<&'static str> = BBTreeSet::new();

	let mut Seen_Ledger:BBTreeSet<&'static str> = BBTreeSet::new();

	for Row in Derivations() {
		if Row.Section == Section::Generators
			&& !Generators().iter().any(|Each| Each.ID == Row.ID)
		{
			Push(
				&mut Findings,
				"MissingGeneratorRow",
				format!(
					"derivation `{}` names generator row `{}` which is not registered in Registry::Generators()",
					Row.ID, Row.ID
				),
				Some(Row.ID),
			);
		}

		if Row.ID.is_empty() {
			Push(
				&mut Findings,
				"EmptyID",
				String::from("a registered derivation has an empty id"),
				None,
			);
		}

		if Row.Version.is_empty() {
			Push(
				&mut Findings,
				"EmptyVersion",
				format!("derivation `{}` has an empty version", Row.ID),
				Some(Row.ID),
			);
		}

		if Row.Description.is_empty() {
			Push(
				&mut Findings,
				"EmptyDescription",
				format!("derivation `{}` has an empty description", Row.ID),
				Some(Row.ID),
			);
		}

		if Row.Verb.is_empty() {
			Push(
				&mut Findings,
				"EmptyVerb",
				format!("derivation `{}` has an empty CLI verb", Row.ID),
				Some(Row.ID),
			);
		}

		if !Seen_Derivations.insert(Row.ID) {
			Push(
				&mut Findings,
				"DuplicateID",
				format!("derivation `{}` is registered more than once", Row.ID),
				Some(Row.ID),
			);
		}

		if !Row.ID.chars().all(|Each| {
			Each.is_ascii_alphanumeric()
				|| matches!(Each, '.' | '_' | '-' | ':')
		}) {
			Push(
				&mut Findings,
				"InvalidID",
				format!(
					"derivation `{}` id must be ASCII letters, digits or . _ - :",
					Row.ID
				),
				Some(Row.ID),
			);
		}

		let Ledger = Row.Ledger;

		for (Field, Value) in [
			("ID", Ledger.ID),
			("Domain", Ledger.Domain),
			("Producer", Ledger.Producer),
			("Source", Ledger.Source),
			("Version", Ledger.Version),
			("Schema", Ledger.Schema),
			("Regen", Ledger.Regen),
			("Policy", Ledger.Policy),
			("Gate", Ledger.Gate),
		] {
			if Value.is_empty() {
				Push(
					&mut Findings,
					"EmptyLedgerField",
					format!(
						"derivation `{}` ledger field {Field} is empty",
						Row.ID
					),
					Some(Row.ID),
				);
			}
		}

		if !Seen_Ledger.insert(Ledger.ID) {
			Push(
				&mut Findings,
				"DuplicateLedgerID",
				format!(
					"derivation `{}` ledger id `{}` is projected more than once",
					Row.ID, Ledger.ID
				),
				Some(Row.ID),
			);
		}

		if Ledger.Inputs.is_empty() {
			Push(
				&mut Findings,
				"EmptyLedgerInputs",
				format!(
					"derivation `{}` ledger row declares no inputs",
					Row.ID
				),
				Some(Row.ID),
			);
		}

		if !::Generator::Provenance::Contract::Policy_Allowed(Ledger.Policy) {
			Push(
				&mut Findings,
				"UnknownLedgerPolicy",
				format!(
					"derivation `{}` ledger policy `{}` is not CheckedIn, BuildOnly, Mixed or DirectiveOnly",
					Row.ID, Ledger.Policy
				),
				Some(Row.ID),
			);
		} else {
			let Outputs:Vec<String> =
				Ledger.Outputs.iter().map(|Each| (*Each).to_string()).collect();

			let Expected =
				::Generator::Provenance::Contract::Expected_Policy(&Outputs);

			if Ledger.Policy != Expected {
				Push(
					&mut Findings,
					"LedgerPolicyMismatch",
					format!(
						"derivation `{}` ledger policy `{}` does not match its outputs (expected `{Expected}`)",
						Row.ID, Ledger.Policy
					),
					Some(Row.ID),
				);
			}

			let Expected_Certificate =
				::Generator::Provenance::Contract::Expected_Certificate_Policy(
					&Outputs,
					Ledger.Certificate,
					Ledger.Gate,
				);

			if !::Generator::Provenance::Contract::Certificate_Policy_Allowed(
				Ledger.Certificate_Policy,
			) {
				Push(
					&mut Findings,
					"UnknownCertificatePolicy",
					format!(
						"derivation `{}` CertificatePolicy `{}` is not \
						 Canonical, GateOnly or DirectiveOnly",
						Row.ID, Ledger.Certificate_Policy
					),
					Some(Row.ID),
				);
			} else if !Expected_Certificate.is_empty()
				&& Ledger.Certificate_Policy != Expected_Certificate
			{
				Push(
					&mut Findings,
					"CertificatePolicyMismatch",
					format!(
						"derivation `{}` CertificatePolicy `{}` does not \
						 match its outputs, certificate and gate (expected \
						 `{Expected_Certificate}`)",
						Row.ID, Ledger.Certificate_Policy
					),
					Some(Row.ID),
				);
			}
		}

		if !Ledger.Certificate.is_empty()
			&& !Ledger.Outputs.iter().any(|Each| *Each == Ledger.Certificate)
		{
			Push(
				&mut Findings,
				"LedgerCertificateNotOutput",
				format!(
					"derivation `{}` certificate `{}` is not one of its declared outputs",
					Row.ID, Ledger.Certificate
				),
				Some(Row.ID),
			);
		}
	}


	// Other artifacts: Rest fact families, generated VS Code absorption
	// consumers and the shared template/build/registry artifacts. They share
	// the ledger id namespace with the derivation rows above, so `Seen_Ledger`
	// rejects duplicates within and across both tables.
	let mut Seen_Artifact_Orders:BBTreeSet<u8> = BBTreeSet::new();

	for Row in Other_Artifacts() {
		let Ledger = Row.Ledger;

		if Row.Order == 0 || !Seen_Artifact_Orders.insert(Row.Order) {
			Push(
				&mut Findings,
				"InvalidArtifactOrder",
				format!(
					"artifact `{}` order {} is zero or repeated",
					Ledger.ID, Row.Order
				),
				Some(Ledger.ID),
			);
		}

		if !Ledger.ID.is_empty()
			&& !Ledger.ID.chars().all(|Each| {
				Each.is_ascii_alphanumeric()
					|| matches!(Each, '.' | '_' | '-' | ':')
			})
		{
			Push(
				&mut Findings,
				"InvalidArtifactID",
				format!(
					"artifact `{}` id must be ASCII letters, digits or . _ - :",
					Ledger.ID
				),
				Some(Ledger.ID),
			);
		}

		for (Field, Value) in [
			("ID", Ledger.ID),
			("Domain", Ledger.Domain),
			("Producer", Ledger.Producer),
			("Source", Ledger.Source),
			("Version", Ledger.Version),
			("Schema", Ledger.Schema),
			("Regen", Ledger.Regen),
			("Policy", Ledger.Policy),
			("Gate", Ledger.Gate),
			("CertificatePolicy", Ledger.Certificate_Policy),
		] {
			if Value.is_empty() {
				Push(
					&mut Findings,
					"EmptyArtifactField",
					format!(
						"artifact `{}` field {Field} is empty",
						Ledger.ID
					),
					Some(Ledger.ID),
				);
			}
		}

		if !Seen_Ledger.insert(Ledger.ID) {
			Push(
				&mut Findings,
				"DuplicateLedgerID",
				format!(
					"artifact `{}` ledger id `{}` is projected more than once",
					Ledger.ID, Ledger.ID
				),
				Some(Ledger.ID),
			);
		}

		if Ledger.Inputs.is_empty() {
			Push(
				&mut Findings,
				"EmptyArtifactInputs",
				format!(
					"artifact `{}` declares no inputs",
					Ledger.ID
				),
				Some(Ledger.ID),
			);
		}

		if !::Generator::Provenance::Contract::Policy_Allowed(Ledger.Policy) {
			Push(
				&mut Findings,
				"UnknownArtifactPolicy",
				format!(
					"artifact `{}` policy `{}` is not CheckedIn, BuildOnly, Mixed or DirectiveOnly",
					Ledger.ID, Ledger.Policy
				),
				Some(Ledger.ID),
			);
		} else {
			let Outputs:Vec<String> =
				Ledger.Outputs.iter().map(|Each| (*Each).to_string()).collect();

			let Expected =
				::Generator::Provenance::Contract::Expected_Policy(&Outputs);

			if Ledger.Policy != Expected {
				Push(
					&mut Findings,
					"ArtifactPolicyMismatch",
					format!(
						"artifact `{}` policy `{}` does not match its outputs (expected `{Expected}`)",
						Ledger.ID, Ledger.Policy
					),
					Some(Ledger.ID),
				);
			}

			let Expected_Certificate =
				::Generator::Provenance::Contract::Expected_Certificate_Policy(
					&Outputs,
					Ledger.Certificate,
					Ledger.Gate,
				);

			if !::Generator::Provenance::Contract::Certificate_Policy_Allowed(
				Ledger.Certificate_Policy,
			) {
				Push(
					&mut Findings,
					"UnknownCertificatePolicy",
					format!(
						"artifact `{}` CertificatePolicy `{}` is not Canonical, GateOnly or DirectiveOnly",
						Ledger.ID, Ledger.Certificate_Policy
					),
					Some(Ledger.ID),
				);
			} else if !Expected_Certificate.is_empty()
				&& Ledger.Certificate_Policy != Expected_Certificate
			{
				Push(
					&mut Findings,
					"CertificatePolicyMismatch",
					format!(
						"artifact `{}` CertificatePolicy `{}` does not match its outputs, certificate and gate (expected `{Expected_Certificate}`)",
						Ledger.ID, Ledger.Certificate_Policy
					),
					Some(Ledger.ID),
				);
			}
		}

		if !Ledger.Certificate.is_empty()
			&& !Ledger.Outputs.iter().any(|Each| *Each == Ledger.Certificate)
		{
			Push(
				&mut Findings,
				"ArtifactCertificateNotOutput",
				format!(
					"artifact `{}` certificate `{}` is not one of its declared outputs",
					Ledger.ID, Ledger.Certificate
				),
				Some(Ledger.ID),
			);
		}
	}

	// Codegen verbs: enum variants, names, order, operations and ledger links.
	let mut Seen_Verbs:BBTreeSet<&'static str> = BBTreeSet::new();

	let mut Seen_Enum_Order:BBTreeSet<u8> = BBTreeSet::new();

	let mut Seen_Operation_Order:BBTreeSet<u8> = BBTreeSet::new();

	for Verb in Codegen_Verbs() {
		if !Seen_Verbs.insert(Verb.Name) {
			Push(
				&mut Findings,
				"DuplicateCodegenVerb",
				format!(
					"codegen verb `{}` is registered more than once",
					Verb.Name
				),
				Some(Verb.Name),
			);
		}

		if !Seen_Enum_Order.insert(Verb.Enum_Order) {
			Push(
				&mut Findings,
				"DuplicateCodegenEnumOrder",
				format!(
					"codegen verb `{}` repeats enum order {}",
					Verb.Name, Verb.Enum_Order
				),
				Some(Verb.Name),
			);
		}

		let Possible = Verb.Enum.to_possible_value();

		let Spelling =
			Possible.as_ref().map(|Each| Each.get_name()).unwrap_or("");

		if Spelling != Verb.Name {
			Push(
				&mut Findings,
				"CodegenVerbSpellingDrift",
				format!(
					"codegen verb `{}` has enum spelling `{Spelling}`",
					Verb.Name
				),
				Some(Verb.Name),
			);
		}

		match Verb.Operation_Order {
			Some(Order) => {
				if !Seen_Operation_Order.insert(Order) {
					Push(
						&mut Findings,
						"DuplicateCodegenOperationOrder",
						format!(
							"codegen verb `{}` repeats operation order {Order}",
							Verb.Name
						),
						Some(Verb.Name),
					);
				}

				if !Verb.Non_Operation.is_empty() {
					Push(
						&mut Findings,
						"CodegenOperationClassified",
						format!(
							"codegen verb `{}` is both an operation and classified non-operation",
							Verb.Name
						),
						Some(Verb.Name),
					);
				}
			},

			None => {
				if Verb.Non_Operation.is_empty() {
					Push(
						&mut Findings,
						"CodegenVerbUnclassified",
						format!(
							"codegen verb `{}` is neither an operation nor classified non-operation",
							Verb.Name
						),
						Some(Verb.Name),
					);
				}

				if !Ledger_ID(Verb).is_empty() {
					Push(
						&mut Findings,
						"CodegenNonOperationLedger",
						format!(
							"non-operation codegen verb `{}` claims ledger id `{}`",
							Verb.Name,
							Ledger_ID(Verb)
						),
						Some(Verb.Name),
					);
				}
			},
		}

		if Verb.Operation_Order.is_some() {
			let Matches = Generators()
				.iter()
				.filter(|Each| {
					Each.Verb == Verb.Name
						&& Each.ID.strip_prefix("Maintain.Codegen.")
							== Some(Verb.Name)
				})
				.count();

			if Matches != 1 {
				Push(
					&mut Findings,
					"CodegenLedgerLink",
					format!(
						"codegen verb `{}` has {Matches} matching generator rows, expected 1",
						Verb.Name
					),
					Some(Verb.Name),
				);
			}
		}
	}

	for Variant in crate::Codegen::Engine::Verb::Enum::value_variants() {
		let Spelling = Variant
			.to_possible_value()
			.map(|Each| Each.get_name().to_string())
			.unwrap_or_default();

		if !Codegen_Verbs().iter().any(|Each| Each.Enum == *Variant) {
			Push(
				&mut Findings,
				"UnregisteredCodegenVariant",
				format!(
					"Verb::Enum variant `{Spelling}` has no Registry::Codegen_Verbs row"
				),
				None,
			);
		}
	}

	let Expected_Operations = Codegen_Operations();

	let Recorded_Operations = crate::Codegen::Engine::All::Operations::Const;

	if Recorded_Operations.len() != Expected_Operations.len() {
		Push(
			&mut Findings,
			"CodegenOperationsCount",
			format!(
				"Operations::Const has {} entries but registry declares {} operations",
				Recorded_Operations.len(),
				Expected_Operations.len()
			),
			None,
		);
	}

	for (Index, (Name, Enum)) in Expected_Operations.iter().enumerate() {
		match Recorded_Operations.get(Index) {
			Some((Recorded_Name, Recorded_Enum))
				if Recorded_Name == Name && Recorded_Enum == Enum => {},

			Some((Recorded_Name, _)) => {
				Push(
					&mut Findings,
					"CodegenOperationsDrift",
					format!(
						"Operations::Const[{Index}] is `{Recorded_Name}` but registry expects `{Name}`"
					),
					None,
				)
			},

			None => {
				Push(
					&mut Findings,
					"CodegenOperationsDrift",
					format!(
						"Operations::Const is missing registry operation `{Name}` at position {Index}"
					),
					None,
				)
			},
		}
	}

	// Gate and validator names must be unique.
	let mut Seen_Gates:BBTreeSet<&'static str> = BBTreeSet::new();

	for Each in Derivation_Gates() {
		if Each.Name.is_empty() || !Seen_Gates.insert(Each.Name) {
			Push(
				&mut Findings,
				"DuplicateGate",
				format!(
					"derivation gate `{}` is empty or registered more than once",
					Each.Name
				),
				Some(Each.Name),
			);
		}
	}

	let mut Seen_Validators:BBTreeSet<&'static str> = BBTreeSet::new();

	for Each in Validators() {
		if Each.Name.is_empty() || !Seen_Validators.insert(Each.Name) {
			Push(
				&mut Findings,
				"DuplicateValidator",
				format!(
					"validator `{}` is empty or registered more than once",
					Each.Name
				),
				Some(Each.Name),
			);
		}
	}

	let Gate_Source = include_str!("Gate.rs");

	let Gate_Checks_Source = include_str!("Gate/Checks.rs");

	let Derivation_Gate_Source = include_str!("Gate/Derivation.rs");

	for Row in Derivations() {
		let Gate = Row.Ledger.Gate;

		if !(Seen_Gates.contains(Gate)
			|| Seen_Validators.contains(Gate)
			|| (Gate_Source.contains(&format!("\"{Gate}\""))
				|| Gate_Checks_Source.contains(&format!("\"{Gate}\""))
				|| Derivation_Gate_Source.contains(&format!("\"{Gate}\""))))
		{
			Push(
				&mut Findings,
				"UnresolvedGate",
				format!(
					"derivation `{}` gate `{Gate}` is neither a derivation gate, a validator nor a named Gate::Fn row",
					Row.ID
				),
				Some(Row.ID),
			);
		}
	}

	for Row in Other_Artifacts() {
		let Gate = Row.Ledger.Gate;

		if !(Seen_Gates.contains(Gate)
			|| Seen_Validators.contains(Gate)
			|| (Gate_Source.contains(&format!("\"{Gate}\""))
				|| Gate_Checks_Source.contains(&format!("\"{Gate}\""))
				|| Derivation_Gate_Source.contains(&format!("\"{Gate}\""))))
		{
			Push(
				&mut Findings,
				"UnresolvedArtifactGate",
				format!(
					"artifact `{}` gate `{Gate}` is neither a derivation gate, a validator nor a named Gate::Fn row",
					Row.Ledger.ID
				),
				Some(Row.Ledger.ID),
			);
		}
	}

	// Catalog behavior must match the registry's domain id/version for every
	// row.
	let Behaviors = crate::Derivation::Catalog::Behavior_Domain_IDs();

	let mut Seen_Behaviors:BBTreeSet<&'static str> = BBTreeSet::new();

	for (Behavior_ID, Domain_ID, Domain_Version) in Behaviors {
		Seen_Behaviors.insert(Behavior_ID);

		match Find_Derivation(Behavior_ID) {
			None => {
				Push(
					&mut Findings,
					"OrphanBehavior",
					format!(
						"catalog behavior `{Behavior_ID}` has no Registry::Derivations row"
					),
					Some(Behavior_ID),
				)
			},

			Some(Row) => {
				if Row.ID != Domain_ID {
					Push(
						&mut Findings,
						"BehaviorIDDrift",
						format!(
							"catalog behavior `{Behavior_ID}` implements domain id `{Domain_ID}`"
						),
						Some(Row.ID),
					);
				}

				if Row.Version != Domain_Version {
					Push(
						&mut Findings,
						"BehaviorVersionDrift",
						format!(
							"derivation `{}` registry version `{}` != implemented VERSION `{Domain_Version}`",
							Row.ID, Row.Version
						),
						Some(Row.ID),
					);
				}
			},
		}
	}

	for Row in Derivations() {
		if !Seen_Behaviors.contains(Row.ID) {
			Push(
				&mut Findings,
				"MissingBehavior",
				format!(
					"derivation `{}` has no Catalog behavior (Run/Emit/Check) registered",
					Row.ID
				),
				Some(Row.ID),
			);
		}
	}

	let mut Seen_CLI:BBTreeSet<&'static str> = BBTreeSet::new();

	for Each in CLI_Verbs() {
		if Each.Name.is_empty() || !Seen_CLI.insert(Each.Name) {
			Push(
				&mut Findings,
				"DuplicateCliVerb",
				format!(
					"CLI verb `{}` is empty or registered more than once",
					Each.Name
				),
				Some(Each.Name),
			);
		}
	}

	Findings
}

fn Run_Product(Root:&Path, DryRun:bool) -> Type<bool> {
	let Mutated =
		::CodegenProduct::Product::Merge::Fn::Fn(Root, DryRun).map(|Each| Each.Changed)?;

	let Projected = ::CodegenProduct::Product::RestBundle::Fn(Root, DryRun)
		.map_err(::Generator::Runtime::Error::Enum::Manifest)?;

	Ok(Mutated || Projected)
}

fn Run_Identity(Root:&Path, DryRun:bool) -> Type<bool> {
	::CodegenIdentity::Identity::Fn::Fn(Root, DryRun)
}

fn Run_Endpoint(Root:&Path, DryRun:bool) -> Type<bool> {
	::CodegenEndpoint::Endpoint::Fn(Root, DryRun)
}

fn Run_Sync(Root:&Path, DryRun:bool) -> Type<bool> {
	::CodegenSync::Sync::Run::Fn::Fn(Root, DryRun)
}

fn Run_Contract(Root:&Path, DryRun:bool) -> Type<bool> {
	::CodegenEngine::Engine::Contract::Fn::Fn(Root, DryRun)
}

fn Run_Reconcile(Root:&Path, _DryRun:bool) -> Type<bool> {
	crate::Codegen::Engine::Reconcile::Fn(Root)
}

fn Run_Tier(Root:&Path, DryRun:bool) -> Type<bool> {
	::CodegenTier::Output::Tier::Fn::Fn(Root, DryRun)
}

fn Run_DirectoryFence(Root:&Path, DryRun:bool) -> Type<bool> {
	::CodegenDirectoryFence::DirectoryFence::Fn::Fn(Root, DryRun)
}

fn Run_Reverse(Root:&Path, DryRun:bool) -> Type<bool> {
	::CodegenReverse::Reverse::Fn::Fn(Root, DryRun)
}

fn Run_MainThreadProtocol(Root:&Path, DryRun:bool) -> Type<bool> {
	::CodegenMainThreadProtocol::MainThreadProtocol::Fn(Root, DryRun)
}

fn Run_Protocol(Root:&Path, DryRun:bool) -> Type<bool> {
	::CodegenProtocol::Protocol::Fn::Fn(Root, DryRun)
}


fn Run_LanguageFeatureSurface(Root:&Path, DryRun:bool) -> Type<bool> {
	::CodegenLanguageFeatureSurface::LanguageFeatureSurface::Fn::Fn(Root, DryRun)
}

fn Run_SkyBridgeAdapters(Root:&Path, DryRun:bool) -> Type<bool> {
	::CodegenSkyBridgeAdapters::SkyBridgeAdapters::Fn(Root, DryRun)
}

fn Run_Services(Root:&Path, DryRun:bool) -> Type<bool> {
	::CodegenServices::Services::Run::Fn(Root, DryRun)
}

fn Run_Transport(Root:&Path, DryRun:bool) -> Type<bool> {
	::CodegenTransport::Output::Transport::Fn::Fn(Root, DryRun)
}

fn Run_DTO(Root:&Path, DryRun:bool) -> Type<bool> {
	::CodegenDTO::Generator::DTO::Fn::Fn(Root, DryRun)
}

fn Run_Profiles(Root:&Path, DryRun:bool) -> Type<bool> {
	crate::Template::Profiles::Project::Fn(Root, DryRun)
		.map_err(::Generator::Runtime::Error::Enum::Refused)
}

fn Run_DiagnosticRegistry(Root:&Path, DryRun:bool) -> Type<bool> {
	::CodegenDiagnosticRegistry::DiagnosticRegistry::Fn(Root, DryRun)
}

fn Run_EnvironmentRegistry(Root:&Path, DryRun:bool) -> Type<bool> {
	::CodegenEnvironmentRegistry::EnvironmentRegistry::Fn(Root, DryRun)
}

fn Run_URISchemeRegistry(Root:&Path, DryRun:bool) -> Type<bool> {
	::CodegenURISchemeRegistry::URISchemeRegistry::Fn(Root, DryRun)
}

fn Run_TerminalRegistry(Root:&Path, DryRun:bool) -> Type<bool> {
	::CodegenTerminalRegistry::TerminalRegistry::Fn(Root, DryRun)
}

fn Run_ValueConverters(Root:&Path, DryRun:bool) -> Type<bool> {
	::CodegenValueConverters::ValueConverters::Fn(Root, DryRun)
}

fn Run_ObjectOwnership(Root:&Path, DryRun:bool) -> Type<bool> {
	::CodegenObjectOwnership::ObjectOwnership::Fn(Root, DryRun)
}

fn Run_PathLayout(Root:&Path, DryRun:bool) -> Type<bool> {
	::CodegenPathLayout::PathLayout::Fn(Root, DryRun)
}

fn Run_EnvironmentDescriptor(Root:&Path, DryRun:bool) -> Type<bool> {
	::CodegenEnvironmentDescriptor::EnvironmentDescriptor::Fn(Root, DryRun)
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;
use clap::ValueEnum;
use Hosted::Derivation::{Finding, Severity};
use ::Generator::Runtime::Error::Result::Type;
use ::GeneratorRegistry::{
	CLI_Verbs,
	Declare_Digest,
	Declare_File,
	Declare_Owner,
	Derivation,
	Derivations,
	Find_Derivation,
	Findings,
	Generation_Schema,
	Generator,
	Generators,
	Input_Declaration,
	Input_Kind,
	Ledger_Row,
	Other_Artifacts,
	Overlaps,
	Owner,
	Owners,
	Section,
	Splice_Allow,
};
