//! # Registry: the one typed registry of generators, derivations, gates, validators and CLI verbs
//!
//! ## Contract
//!
//! - `Owners`, `Findings`, `Overlaps`, `Splice_Allow` and `Generation_Schema`:
//!   the typed generation-ledger metadata tables (owner rows, report-mode
//!   overlap findings, allowlisted duplicate outputs and splice sources).
//! - `Generators`: every generator row of the generation ledger (codegen
//!   operations, Build/Mountain emitters, Water/Exchange emitters) with its
//!   ledger columns and optional codegen `Verb` link.
//! - `Derivations`: every catalog derivation domain with its domain id/version,
//!   description, CLI verb and generation-ledger projection (`Artifacts[]` or
//!   the `Generators[]` row for the folded DTO generator).
//! - `Other_Artifacts`: declared artifact families that are not catalog domains
//!   (`Maintain.Template`, `Rest.Fact.TauriConfig`) kept in ledger order.
//! - `Ledger`: the owned in-memory generation-ledger view built from these
//!   tables (no JSON round-trip); `Projection` renders the same tables as typed
//!   `Store::Derived::Kind::GenerationRegistry` rows for cross-Element
//!   consumers such as Exchange.
//! - `Codegen_Verbs`: every `Codegen::Engine::Verb::Enum` spelling with its
//!   clap help description, enum order, build-operation order (or explicit
//!   non-operation classification), ledger id and dispatch function pointer.
//! - `Input_Kind` / `Input_Declaration` and `Declare_File` / `Declare_Owner` /
//!   `Declare_Digest`: the typed explicit input declarations (files, owners,
//!   digests) carried by every gate and validator row so change-impact
//!   selection maps changed files and generator rows to impacted checks.
//! - `Derivation_Gates`: every `Gate::Derivation::Fn` outcome with its runner
//!   and declared inputs.
//! - `Validators`: every `Validate::Registry::All` checker with its runner and
//!   declared inputs.
//! - `Cli_Verbs`: the registry-backed CLI verbs derived from `Codegen`,
//!   `Derivations` and the `Verb` of each derivation row.
//! - `Ledger_Findings(Root)`: fails on any missing, duplicate, unexpected or
//!   drifted row/section between the published `DerivedGenerationRegistry` rows
//!   and these typed tables (no JSON round-trip).
//! - `Validate()`: structural and cross-table checks (duplicates, empty
//!   columns, policy vs outputs, certificate in outputs, codegen verb links,
//!   operation/enum order, gate resolution, behavior domain id/version).
//! - `JSON()`: machine-readable registry projection (rows, gates and validators
//!   with their declared inputs, CLI verbs) for consumers that previously kept
//!   hand lists.
//!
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

/// Schema tag of the rendered registry projection.
pub const Schema:&str = "Land.GeneratorRegistry/1";

/// Schema tag of the rendered generation ledger.
pub const Generation_Schema:&str = "Land.Generation/1";

/// One owner row of the generation ledger.
#[derive(Clone, Copy)]
pub struct Owner {
	/// Owner name (`Maintain`, `Water`, `Exchange`, `Common`).
	pub Name:&'static str,

	/// Owner root relative to the Land root (`Element/<Name>`).
	pub Root:&'static str,

	/// Capabilities the owner provides.
	pub Provides:&'static [&'static str],
}

/// One report-mode overlap finding row of the generation ledger.
#[derive(Clone, Copy)]
pub struct Ledger_Finding {
	/// Stable finding id.
	pub ID:&'static str,

	/// The finding detail.
	pub Detail:&'static str,

	/// Finding mode; only `Report` is accepted.
	pub Mode:&'static str,

	/// The generator ids that write the overlapping trees.
	pub Writers:&'static [&'static str],
}

/// Which section of the generation ledger owns a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
	Generators,

	Artifacts,
}

/// Generation-ledger projection of one catalog derivation (`Artifacts[]` row,
/// or the `Generators[]` row for `Maintain.Codegen.DTO`).
#[derive(Clone, Copy)]
pub struct Ledger_Row {
	pub ID:&'static str,

	pub Domain:&'static str,

	pub Producer:&'static str,

	pub Source:&'static str,

	pub Version:&'static str,

	pub Schema:&'static str,

	pub Certificate:&'static str,

	pub Certificate_Policy:&'static str,

	pub Inputs:&'static [&'static str],

	pub Outputs:&'static [&'static str],

	pub Regen:&'static str,

	pub Policy:&'static str,

	pub Gate:&'static str,
}

/// One generator row in the generation ledger (`Generators[]`).
#[derive(Clone, Copy)]
pub struct Generator {
	pub ID:&'static str,

	pub Owner:&'static str,

	pub Producer:&'static str,

	pub Source:&'static str,

	pub Version:&'static str,

	pub Schema:&'static str,

	pub Certificate:&'static str,

	pub Certificate_Policy:&'static str,

	pub Regen:&'static str,

	pub Policy:&'static str,

	pub Status:&'static str,

	pub Model:&'static str,

	pub Inputs:&'static [&'static str],

	pub Outputs:&'static [&'static str],

	pub Renderer:&'static str,

	pub Effect:&'static str,

	pub Gate:&'static str,

	/// Codegen verb spelling when this generator is a `Codegen` operation;
	/// empty otherwise.
	pub Verb:&'static str,
}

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

	/// `Generators[]` ledger id owned by this verb; empty for a non-generator.
	pub Ledger_ID:&'static str,

	/// 1-based position in `Codegen::Engine::Verb::Enum` (clap help order).
	pub Enum_Order:u8,

	/// Dispatch target called by `Codegen::Engine::Run::Fn`.
	pub Run:
		fn(&std::path::Path, bool) -> ::Generator::Runtime::Error::Result::Type<bool>,
}

/// One catalog derivation domain and its ledger projection.
#[derive(Clone, Copy)]
pub struct Derivation {
	/// Stable domain id (`Hosted::Derivation::Domain::ID`).
	pub ID:&'static str,

	/// Domain version (`Hosted::Derivation::Domain::VERSION`).
	pub Version:&'static str,

	pub Description:&'static str,

	/// Top-level CLI verb that regenerates or checks this domain.
	pub Verb:&'static str,

	/// Ledger section that owns `Ledger.ID`.
	pub Section:Section,

	/// 1-based order in the committed `Artifacts[]` array; `None` when the row
	/// lives in `Generators[]`.
	pub Artifact_Order:Option<u8>,

	pub Ledger:Ledger_Row,
}

/// One declared artifact family that is not a catalog derivation.
#[derive(Clone, Copy)]
pub struct Extra_Artifact {
	pub Order:u8,

	pub Ledger:Ledger_Row,
}

/// How one declared validator or gate input is matched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input_Kind {
	/// A root-relative file, directory or glob.
	File,

	/// A `Registry::Owners` name whose tree or generated outputs are read.
	Owner,

	/// A generation-ledger input or output selector (`path` or `path#Section`).
	Digest,
}

impl Input_Kind {
	/// The wire spelling of this input kind.
	pub fn Label(&self) -> &'static str {
		match self {
			Self::File => "file",

			Self::Owner => "owner",

			Self::Digest => "digest",
		}
	}
}

/// One explicit validator or gate input declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Input_Declaration {
	/// Whether the value names a file, an owner or a digest selector.
	pub Kind:Input_Kind,

	/// File path/directory/glob, owner name or ledger selector.
	pub Value:&'static str,
}

/// Declare one file, directory or glob input.
pub const fn Declare_File(Value:&'static str) -> Input_Declaration {
	Input_Declaration { Kind:Input_Kind::File, Value }
}

/// Declare one owner input (`Registry::Owners` name).
pub const fn Declare_Owner(Value:&'static str) -> Input_Declaration {
	Input_Declaration { Kind:Input_Kind::Owner, Value }
}

/// Declare one generation-ledger selector input (`path` or `path#Section`).
pub const fn Declare_Digest(Value:&'static str) -> Input_Declaration {
	Input_Declaration { Kind:Input_Kind::Digest, Value }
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

	/// Explicit inputs that map changed files and generator rows to this validator.
	pub Inputs:&'static [Input_Declaration],

	pub Run: fn(
		&crate::Validate::Options::Struct,
	) -> crate::Validate::Report::Report,
}

/// Which CLI surface exposes a registry verb.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cli_Kind {
	Codegen,

	Derivations,

	Domain,
}

/// One registry-backed CLI verb.
#[derive(Clone, Copy)]
pub struct Cli_Verb {
	pub Name:&'static str,

	pub Description:&'static str,

	pub Kind:Cli_Kind,
}

/// Every owner row in committed generation-ledger order.
pub fn Owners() -> &'static [Owner] {
	static ROWS:&[Owner] = &[
		Owner {
			Name:"Maintain",

			Root:"Element/Maintain",

			Provides:&["Codegen", "Build::Transaction::Mountain"],
		},
		Owner { Name:"Water", Root:"Element/Water", Provides:&["Emit"] },
		Owner {
			Name:"Exchange",

			Root:"Element/Exchange",

			Provides:&["Catalog"],
		},
		Owner { Name:"Common", Root:"Element/Common", Provides:&["DTO"] },
	];

	ROWS
}

/// Every report-mode overlap finding in committed generation-ledger order.
pub fn Findings() -> &'static [Ledger_Finding] {
	static ROWS:&[Ledger_Finding] = &[
		Ledger_Finding {
			ID:"Generation.Findings.MaintainWaterTrees",

			Detail:"Maintain Codegen and Build/Mountain write generated files \
			 under Element/*/Source/**/Generated and \
			 Element/Mountain/Configuration/Generated/Rest; Water Emit writes \
			 Element/Mountain/Configuration/Generated/Water and \
			 Element/Mountain/Configuration/Override/Water. The roots are \
			 disjoint at HEAD; the shared Element generated-tree boundary \
			 stays a report-mode finding until owner-named trees land.",

			Mode:"Report",

			Writers:&["Maintain.Codegen.Sync", "Water.Emit.Emit"],
		},
		Ledger_Finding {
			ID:"Generation.Findings.CocoonGeneratedRoots",

			Detail:"Cocoon receives Maintain Codegen Reverse output under \
			 Element/Cocoon/Source/Protocol/Generated and Water Emit Cocoon \
			 output under Element/Cocoon/Configuration/Generated. Both are \
			 generated Cocoon TypeScript under distinct roots.",

			Mode:"Report",

			Writers:&["Maintain.Codegen.Reverse", "Water.Emit.Cocoon"],
		},
		Ledger_Finding {
			ID:"Generation.Findings.MountainGeneratedRoots",

			Detail:"Mountain receives Rest tables from Maintain Build/Mountain \
			 under Configuration/Generated/Rest, IPC tables from Maintain \
			 Codegen Sync under Configuration/Source/IPC/Generated, and Water \
			 surface tables under Configuration/Generated/Water. The three \
			 generated trees are disjoint at HEAD.",

			Mode:"Report",

			Writers:&[
				"Maintain.Build.Mountain.Registries",
				"Maintain.Codegen.Sync",
				"Water.Emit.Emit",
			],
		},
	];

	ROWS
}

/// Output paths whose duplicate producer is allowlisted in report mode.
pub fn Overlaps() -> &'static [&'static str] {
	&["Element/Mountain/tauri.conf.json"]
}

/// Sources whose splice calls are allowlisted; every current splicing source
/// is listed explicitly and must name a registered generator source.
pub fn Splice_Allow() -> &'static [&'static str] {
	&[
		"Element/Maintain/Codegen/Source/Generator/Reverse/Fn.rs",
		"Element/Water/Emit/Source/Stage/Emit.rs",
	]
}

/// Every `Generators[]` row in committed ledger order.
pub fn Generators() -> &'static [Generator] {
	static ROWS:&[Generator] = &[
		Generator {
			ID:"Maintain.Codegen.Product",

			Owner:"Maintain",

			Producer:"Maintain Codegen Product",

			Source:"Element/Maintain/Codegen/Source/Product.rs",

			Version:"1.0.0",

			Schema:"Land.Product/1",

			Certificate:"",

			Regen:"cargo run -q -p Maintain -- Codegen Product",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Legacy",

			Model:"Product::Document at Element/Sky/Public/product.json plus the resolved Product* environment overlay",

			Inputs:&[
				"Element/Sky/Public/product.json",
				"Product* environment variables",
			],

			Outputs:&["Element/Sky/Public/product.json"],

			Renderer:"JSON",

			Effect:"Merge the resolved Product* variables into product.json when the bytes differ",

			Gate:"CodegenCheck",

			Verb:"Product",
		},
		Generator {
			ID:"Maintain.Codegen.Identity",

			Owner:"Maintain",

			Producer:"Maintain Codegen Identity",

			Source:"Element/Maintain/Codegen/Source/Generator/Identity/Fn.rs",

			Version:"1.0.0",

			Schema:"Land.Codegen.Identity/1",

			Certificate:"",

			Regen:"cargo run -q -p Maintain -- Codegen Identity",

			Policy:"Mixed",

			Certificate_Policy:"GateOnly",

			Status:"Legacy",

			Model:"Codegen::Identity::Struct projected from product.json plus the folded LanguageID/Vocabulary enums, derived-store identifier rows and the BuildInfo product/version/channel/commit projections",

			Inputs:&[
				"Element/Sky/Public/product.json",
				"LandBuildDate/LandBuildKind/LandBuildPlatform/LandBuildFeatures environment variables",
			],

			Outputs:&[
				"Element/Common/TypeScript/Generated/ProductIdentity.ts",
				"Element/Common/TypeScript/Generated/ProductIdentity/Constants.ts",
				"Element/Common/Configuration/Source/Generated/ProductIdentity.rs",
				"Element/Common/Configuration/Source/Generated/BuildInfo.rs",
				"Element/Common/TypeScript/Generated/BuildInfo.ts",
				"Documentation/Generated/BuildInfo.md",
				"Element/Mountain/tauri.conf.json",
				"Element/Common/Configuration/Source/Generated/IdentifierVocabulary.rs",
				"Element/Common/Configuration/Source/Generated/ContextKey.rs",
				"Element/Common/TypeScript/Generated/ContextKey.ts",
				"Target/Knowledge.redb#DerivedIdentifierVocabulary",
				"Element/Mountain/Target/release/product.json",
				"Element/Mountain/Target/debug/product.json",
				"Element/Sky/Target/product.json",
				"Target/release/product.json",
				"Target/debug/product.json",
			],

			Renderer:"tsrs",

			Effect:"Emit the typed identity module (Common TypeScript + Rust), the BuildInfo Rust/TS/Docs/Tauri projections and the folded identifier-vocabulary Rust module, publish DerivedIdentifierVocabulary rows to Target/Knowledge.redb, fan product.json copies into the runtime targets and return whether any output changed",

			Gate:"CodegenCheck",

			Verb:"Identity",
		},
		Generator {
			ID:"Maintain.Codegen.Sync",

			Owner:"Maintain",

			Producer:"Maintain Codegen Sync",

			Source:"Element/Maintain/Codegen/Source/Sync.rs",

			Version:"1.0.0",

			Schema:"Land.Codegen.Sync/1",

			Certificate:"",

			Regen:"cargo run -q -p Maintain -- Codegen Sync",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Legacy",

			Model:"Common::IPC::{Channel,SkyEvent,Route} rows plus the Wind/Sky/Mountain handler and discard vocabularies",

			Inputs:&[
				"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",
				"Element/Common/Configuration/Source/Workbench/IPC/SkyEvent.rs",
				"Element/Common/Configuration/Source/Runtime/Build/Define.rs",
				"Element/Common/Configuration/Source/Workbench/IPC/ChannelStub.rs",
				"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers",
			],

			Outputs:&[
				"Element/Mountain/Configuration/Source/IPC/Generated/HandlerRegistry.rs",
				"Element/Sky/Source/Function/Generated/SkyChannels.ts",
				"Element/Wind/Source/IPC/SkyEvent.ts",
				"Element/Wind/Source/IPC/Channel.ts",
				"Element/Wind/Source/IPC/Generated/ChannelEvent.ts",
				"Element/Wind/Source/IPC/ChannelRouteMap.ts",
				"Element/Wind/Source/Configuration/Defines.ts",
				"Element/Mountain/Configuration/Source/IPC/Generated/DiscardVocabulary.rs",
				"Element/Wind/Source/IPC/ChannelStubMap.ts",
			],

			Renderer:"tsrs",

			Effect:"Render and write the nine IPC and registry mirrors when their bytes differ",

			Gate:"CodegenCheck",

			Verb:"Sync",
		},
		Generator {
			ID:"Maintain.Codegen.Contract",

			Owner:"Maintain",

			Producer:"Maintain",

			Source:"Element/Maintain/Codegen/Source/Engine/Contract.rs",

			Version:"1.0.0",

			Schema:"Land.Codegen.Contract/1",

			Certificate:"",

			Regen:"cargo run -q -p Maintain -- Codegen Contract",

			Policy:"Mixed",

			Certificate_Policy:"GateOnly",

			Status:"Legacy",

			Model:"Derive::IPC::Project::Operation::Operation for the pinned diskFileSystemProviderClient.stat operation",

			Inputs:&[
				"Dependency/Microsoft/Dependency/Editor/src/vs/platform/files/common/diskFileSystemProviderClient.ts",
			],

			Outputs:&[
				"Target/Knowledge/Plan/IPC.redb",
				"Target/Knowledge/Plan/IPCStat.ts",
				"Element/Wind/Source/Service/Generated/IPCStat.ts",
			],

			Renderer:"tsrs",

			Effect:"Record the IPC operation plan and write its TypeScript projection and export receipt",

			Gate:"CodegenCheck",

			Verb:"Contract",
		},
		Generator {
			ID:"Maintain.Codegen.Tier",

			Owner:"Maintain",

			Producer:"Maintain Codegen Tier",

			Source:"Element/Maintain/Codegen/Source/Output/Tier.rs",

			Version:"1.0.0",

			Schema:"Land.Codegen.Tier/1",

			Certificate:"",

			Regen:"cargo run -q -p Maintain -- Codegen Tier",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Legacy",

			Model:"Codegen::Output::Tier::Capability rows (name, allowed values, default)",

			Inputs:&["Element/Maintain/Codegen/Source/Tier.ts"],

			Outputs:&["Element/Wind/Source/Utility/Tier.ts"],

			Renderer:"tsrs",

			Effect:"Emit the Wind tier mirror from the capability table",

			Gate:"CodegenCheck",

			Verb:"Tier",
		},
		Generator {
			ID:"Maintain.Codegen.DirectoryFence",

			Owner:"Maintain",

			Producer:"Maintain Codegen DirectoryFence",

			Source:"Element/Maintain/Codegen/Source/Generator/DirectoryFence/Fn.rs",

			Version:"1.0.0",

			Schema:"Land.Codegen.DirectoryFence/1",

			Certificate:"",

			Regen:"cargo run -q -p Maintain -- Codegen DirectoryFence",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Registered",

			Model:"Runtime::Walk::Skip::Build::Const, Dependency::Const, Generated::Const and Cache::Const",

			Inputs:&["Element/Maintain/Runtime/Source/Runtime/Walk/Skip"],

			Outputs:&[
				"Element/Maintain/Configuration/Source/Gate/Shell/Skip.rs",
				"Element/Maintain/Configuration/Source/Run/Lifecycle/Process/Orchestrate/Launch/Watcher/Skip.rs",
				"Element/Exchange/Configuration/Source/Atlas/Skip.rs",
				"Element/Water/Research/Keys/Source/Boundary/Contract/Skip.rs",
			],

			Renderer:"Raw",

			Effect:"Project the four per-owner directory fences from the one shared Runtime::Walk::Skip owner",

			Gate:"CodegenCheck",

			Verb:"DirectoryFence",
		},
		Generator {
			ID:"Maintain.Codegen.Reverse",

			Owner:"Maintain",

			Producer:"Maintain Codegen Reverse",

			Source:"Element/Maintain/Codegen/Source/Generator/Reverse/Fn.rs",

			Version:"1.0.0",

			Schema:"Land.Codegen.Reverse/1",

			Certificate:"",

			Regen:"cargo run -q -p Maintain -- Codegen Reverse",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Legacy",

			Model:"Derive::Reverse::Project::Derived rows: the route rows plus the ExtHost protocol projection selected from the Rest Store::Contract::Proxy and Store::Contract::Schema rows",

			Inputs:&[
				"Derive::Reverse route rows",
				"Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts (authored sections)",
			],

			Outputs:&[
				"Element/Cocoon/Source/Protocol/Generated/ReverseRoutes.ts",
				"Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts#RouteFacts",
				"Element/Cocoon/Source/Protocol/Generated/ReverseAdapters.ts",
				"Element/Cocoon/Source/Protocol/Generated/ReverseProtocol.ts",
			],

			Renderer:"tsrs",

			Effect:"Render the reverse route manifest, the typed reverse route adapters and the ExtHost protocol projection, and splice the generated RouteFacts section into the authored policy",

			Gate:"CodegenCheck",

			Verb:"Reverse",
		},
		Generator {
			ID:"Maintain.Codegen.Services",

			Owner:"Maintain",

			Producer:"Maintain Codegen Services",

			Source:"Element/Maintain/Codegen/Source/Generator/Services/Run.rs",

			Version:"1.0.0",

			Schema:"Land.Codegen.Services/1",

			Certificate:"",

			Regen:"cargo run -q -p Maintain -- Codegen Services",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Legacy",

			Model:"typed Maintain::Codegen::Generator::Services::Record::Manifest table plus Rest service and schema facts",

			Inputs:&[
				"Element/Maintain/Codegen/Source/Generator/Services/Record/Manifest.rs",
				"Target/Knowledge.redb#Contract.Service",
				"Target/Knowledge.redb#Contract.Schema",
			],

			Outputs:&[
				"Element/Sky/Source/Function/Sky/Bridge/Services.d.ts",
				"Element/Sky/Source/Function/Sky/Bridge/Services.Registry.ts",
				"Element/Common/Configuration/Source/Generated/ServiceRegistry.rs",
			],

			Renderer:"tsrs",

			Effect:"Render the Sky bridge service-bag declarations from the manifest and facts",

			Gate:"CodegenCheck",

			Verb:"Services",
		},
		Generator {
			ID:"Maintain.Codegen.Transport",

			Owner:"Maintain",

			Producer:"Maintain Codegen Transport",

			Source:"Element/Maintain/Codegen/Source/Output/Transport.rs",

			Version:"1.0.0",

			Schema:"Land.Codegen.Transport/1",

			Certificate:"",

			Regen:"cargo run -q -p Maintain -- Codegen Transport",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Legacy",

			Model:"Common::Transport::Manifest::Entry rows derived by Derive::Transport from the Rest facts, Common IPC/SkyEvent registries, Water RPC/Route/MainContext tables, Vine RPC/proto, Maintain ReverseRoutes, HandlerRegistry, EffectClaims and ChannelServer CHANNELS",

			Inputs:&[
				"Target/Knowledge.redb#Contract.Channel",
				"Target/Knowledge.redb#Contract.Command",
				"Target/Knowledge.redb#Contract.Proxy",
				"Target/Knowledge.redb#Contract.Schema",
				"Target/Knowledge.redb#Contract.Service",
				"Target/Knowledge.redb#Inventory.Surface",
				"Target/Knowledge.redb#Lifecycle.Event",
				"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",
				"Element/Common/Configuration/Source/Workbench/IPC/SkyEvent.rs",
				"Element/Common/Configuration/Source/Workbench/IPC/ChannelStub.rs",
				"Element/Mountain/Configuration/Generated/Water/RPC.rs",
				"Element/Mountain/Configuration/Generated/Water/Route.rs",
				"Element/Cocoon/Configuration/Generated/MainContext.ts",
				"Element/Vine/Configuration/Generated/RPC.rs",
				"Element/Vine/Configuration/Generated/Water.proto",
				"Element/Cocoon/Source/Protocol/Generated/ReverseRoutes.ts",
				"Element/Mountain/Configuration/Source/IPC/Generated/HandlerRegistry.rs",
				"Element/Mountain/Configuration/Generated/Rest/EffectClaims.rs",
				"Element/Mountain/Configuration/Source/IPC/ChannelServer/Registry.rs",
			],

			Outputs:&[
				"Element/Mountain/Configuration/Generated/Transport/Manifest.rs",
				"Element/Mountain/Configuration/Generated/Transport/DispatchGraph.rs",
				"Element/Wind/Source/Transport/Generated/DispatchGraph.ts",
			],

			Renderer:"tsrs",

			Effect:"Render the Rust transport manifest table and the Rust and TypeScript dispatch graphs from the derived rows when their bytes differ",

			Gate:"CodegenCheck",

			Verb:"Transport",
		},
		Generator {
			ID:"Maintain.Build.Mountain.Environment",

			Owner:"Maintain",

			Producer:"Mountain Build",

			Source:"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Config/Environment.rs",

			Version:"1.0.0",

			Schema:"Land.Mountain.Environment/1",

			Certificate:"",

			Regen:"cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Legacy",

			Model:"Compositional::Environment::Prewarm rows over the resolved environment",

			Inputs:&[
				"Resolved .env.Land* environment",
				"Discovered environment keys",
			],

			Outputs:&[
				"Element/Mountain/Configuration/Generated/Rest/Environment.rs",
			],

			Renderer:"Raw",

			Effect:"Write the prewarmed environment module and fold environment directives into the build record",

			Gate:"MountainSourceGeneratedCheck",

			Verb:"",
		},
		Generator {
			ID:"Maintain.Build.Mountain.EditorModel",

			Owner:"Maintain",

			Producer:"Mountain Build",

			Source:"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Model.rs",

			Version:"1.0.0",

			Schema:"Land.Mountain.EditorModel/1",

			Certificate:"",

			Regen:"cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Legacy",

			Model:"Lower::Lowering::Entry::Plan::Fn over the Editor plan record in Knowledge.redb",

			Inputs:&[
				"Target/Knowledge.redb#Build.Plan.Editor",
				"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Model/Header/EditorModel.md",
			],

			Outputs:&[
				"Element/Mountain/Configuration/Generated/Rest/EditorModel.rs",
			],

			Renderer:"Raw",

			Effect:"Lower the Editor plan and write EditorModel.rs",

			Gate:"MountainSourceGeneratedCheck",

			Verb:"",
		},
		Generator {
			ID:"Maintain.Build.Mountain.TrackModel",

			Owner:"Maintain",

			Producer:"Mountain Build",

			Source:"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Model.rs",

			Version:"1.0.0",

			Schema:"Land.Mountain.TrackModel/1",

			Certificate:"",

			Regen:"cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Legacy",

			Model:"Lower::Track model derived from the Mountain source tree",

			Inputs:&[
				"Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest",
				"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Model/Header/TrackModel.md",
			],

			Outputs:&[
				"Element/Mountain/Configuration/Generated/Rest/TrackModel.rs",
			],

			Renderer:"Raw",

			Effect:"Derive the track registration table and write TrackModel.rs",

			Gate:"TrackModelCheck",

			Verb:"",
		},
		Generator {
			ID:"Maintain.Build.Mountain.Cfg",

			Owner:"Maintain",

			Producer:"Mountain Build",

			Source:"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Config/Cfg.rs",

			Version:"1.0.0",

			Schema:"Land.Mountain.Cfg/1",

			Certificate:"",

			Regen:"cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy:"DirectiveOnly",

			Certificate_Policy:"DirectiveOnly",

			Status:"Legacy",

			Model:"Constructive::Emit::Emit_Cfg_Flags over the active rails in Knowledge.redb",

			Inputs:&["Target/Knowledge.redb#Contract.Selection"],

			Outputs:&[],

			Renderer:"Raw",

			Effect:"Fold the cfg and check-cfg directives into the build record",

			Gate:"MountainSourceGeneratedCheck",

			Verb:"",
		},
		Generator {
			ID:"Maintain.Build.Mountain.Agent",

			Owner:"Maintain",

			Producer:"Mountain Build",

			Source:"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Fact/Agent/Fn.rs",

			Version:"1.0.0",

			Schema:"Land.Mountain.Agent/1",

			Certificate:"",

			Regen:"cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Legacy",

			Model:"Common::Agent::Directory::Row joined with Common::Agent::Directory policy",

			Inputs:&["Target/Knowledge.redb#Upstream.PromptLocation"],

			Outputs:&[
				"Element/Mountain/Configuration/Generated/Rest/AgentDirectories.rs",
			],

			Renderer:"Raw",

			Effect:"Write the agent directory module",

			Gate:"MountainSourceGeneratedCheck",

			Verb:"",
		},
		Generator {
			ID:"Maintain.Build.Mountain.Constants",

			Owner:"Maintain",

			Producer:"Mountain Build",

			Source:"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Fact/Constants/Fn.rs",

			Version:"1.0.0",

			Schema:"Land.Mountain.Constants/1",

			Certificate:"",

			Regen:"cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Legacy",

			Model:"Rest::Fact::Constants::Row projected to the selected Rust consts",

			Inputs:&["Target/Knowledge.redb#Upstream.Constant"],

			Outputs:&[
				"Element/Mountain/Configuration/Generated/Rest/Constants.rs",
			],

			Renderer:"Raw",

			Effect:"Write the selected upstream constants",

			Gate:"MountainSourceGeneratedCheck",

			Verb:"",
		},
		Generator {
			ID:"Maintain.Build.Mountain.TauriConfig",

			Owner:"Maintain",

			Producer:"Mountain Build",

			Source:"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Fact/TauriConfig/Fn.rs",

			Version:"1.0.0",

			Schema:"Land.Mountain.TauriConfig/1",

			Certificate:"",

			Regen:"cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Legacy",

			Model:"Common::TauriConfig::Row projected to the selected Rust consts",

			Inputs:&["Target/Knowledge.redb#Upstream.TauriConfig"],

			Outputs:&[
				"Element/Mountain/Configuration/Generated/Rest/TauriConfig.rs",
			],

			Renderer:"Raw",

			Effect:"Write the Tauri configuration constants",

			Gate:"MountainSourceGeneratedCheck",

			Verb:"",
		},
		Generator {
			ID:"Maintain.Build.Mountain.Lifecycle",

			Owner:"Maintain",

			Producer:"Mountain Build",

			Source:"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Fact/Lifecycle/Fn.rs",

			Version:"1.0.0",

			Schema:"Land.Mountain.Lifecycle/1",

			Certificate:"",

			Regen:"cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Legacy",

			Model:"Common::LifecyclePhase::Row projected to u8 consts",

			Inputs:&["Target/Knowledge.redb#Upstream.LifecyclePhase"],

			Outputs:&[
				"Element/Mountain/Configuration/Generated/Rest/Lifecycle.rs",
			],

			Renderer:"Raw",

			Effect:"Write the lifecycle phase constants",

			Gate:"MountainSourceGeneratedCheck",

			Verb:"",
		},
		Generator {
			ID:"Maintain.Build.Mountain.EffectClaims",

			Owner:"Maintain",

			Producer:"Mountain Build",

			Source:"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Fact/EffectClaims/Fn.rs",

			Version:"1.0.0",

			Schema:"Land.Mountain.EffectClaims/1",

			Certificate:"",

			Regen:"cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Legacy",

			Model:"Rest::Fact::EffectClaims::Row rows",

			Inputs:&["Target/Knowledge.redb#Upstream.EffectClaim"],

			Outputs:&[
				"Element/Mountain/Configuration/Generated/Rest/EffectClaims.rs",
			],

			Renderer:"Raw",

			Effect:"Write the effect claim table and domain predicates",

			Gate:"MountainEffectClaimsCheck",

			Verb:"",
		},
		Generator {
			ID:"Maintain.Build.Mountain.MainThreadOwnership",

			Owner:"Maintain",

			Producer:"Mountain Build",

			Source:"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Fact/MainThreadOwnership/Fn.rs",

			Version:"1.0.0",

			Schema:"Land.Mountain.MainThreadOwnership/1",

			Certificate:"",

			Regen:"cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Legacy",

			Model:"Store::Derived::MainThreadProtocol rows with explicit RawRelay, MountainForward, Guard and Origin",

			Inputs:&["Target/Knowledge.redb#DerivedMainThreadProtocol"],

			Outputs:&[
				"Element/Mountain/Configuration/Generated/Rest/MainThreadOwnership.rs",
			],

			Renderer:"Raw",

			Effect:"Write the generated MainThread ownership lookup from the derived MainThreadProtocol rows",

			Gate:"MountainSourceGeneratedCheck",

			Verb:"",
		},
		Generator {
			ID:"Maintain.Build.Mountain.ExpandedRegistries",

			Owner:"Maintain",

			Producer:"Model from Knowledge.redb",

			Source:"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Registry.rs",

			Version:"1.0.0",

			Schema:"Land.Mountain.ExpandedRegistries/1",

			Certificate:"",

			Regen:"cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Legacy",

			Model:"Constructive::Emit::Expanded_Registries (Terminal table)",

			Inputs:&["Target/Knowledge.redb#Contract.Command"],

			Outputs:&[
				"Element/Mountain/Configuration/Generated/Rest/Terminals.rs",
			],

			Renderer:"Raw",

			Effect:"Write the expanded-only terminal registry table",

			Gate:"MountainSourceGeneratedCheck",

			Verb:"",
		},
		Generator {
			ID:"Maintain.Build.Mountain.Registries",

			Owner:"Maintain",

			Producer:"Model from Knowledge.redb",

			Source:"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Registry.rs",

			Version:"1.0.0",

			Schema:"Land.Mountain.Registries/1",

			Certificate:"",

			Regen:"cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Legacy",

			Model:"Constructive::Emit::Registries settled registry set",

			Inputs:&["Target/Knowledge.redb#Contract.Command"],

			Outputs:&[
				"Element/Mountain/Configuration/Generated/Rest/Conditions.rs",
				"Element/Mountain/Configuration/Generated/Rest/Mined.rs",
				"Element/Mountain/Configuration/Generated/Rest/Consumers.rs",
				"Element/Mountain/Configuration/Generated/Rest/Schemas.rs",
				"Element/Mountain/Configuration/Generated/Rest/Services.rs",
				"Element/Mountain/Configuration/Generated/Rest/Boundaries.rs",
				"Element/Mountain/Configuration/Generated/Rest/Channels.rs",
				"Element/Mountain/Configuration/Generated/Rest/Proxies.rs",
				"Element/Mountain/Configuration/Generated/Rest/ExtensionPoints.rs",
				"Element/Mountain/Configuration/Generated/Rest/StateFamilies.rs",
				"Element/Mountain/Configuration/Generated/Rest/Menus.rs",
				"Element/Mountain/Configuration/Generated/Rest/Hosts.rs",
				"Element/Mountain/Configuration/Generated/Rest/HostEntries.rs",
				"Element/Mountain/Configuration/Generated/Rest/Capabilities.rs",
				"Element/Mountain/Configuration/Generated/Rest/Extensions.rs",
				"Element/Mountain/Configuration/Generated/Rest/Keybindings.rs",
				"Element/Mountain/Configuration/Generated/Rest/Requirement.rs",
				"Element/Mountain/Configuration/Generated/Rest/Hooks.rs",
				"Element/Mountain/Configuration/Generated/Rest/Compositions.rs",
				"Element/Mountain/Configuration/Generated/Rest/Selections.rs",
				"Element/Mountain/Configuration/Generated/Rest/Rails.rs",
				"Element/Mountain/Configuration/Generated/Rest/Subscriptions.rs",
				"Element/Mountain/Configuration/Generated/Rest/Connections.rs",
				"Element/Mountain/Configuration/Generated/Rest/Freezes.rs",
				"Element/Mountain/Configuration/Generated/Rest/Locks.rs",
				"Element/Mountain/Configuration/Generated/Rest/Views.rs",
				"Element/Mountain/Configuration/Generated/Rest/Concepts.rs",
				"Element/Mountain/Configuration/Generated/Rest/Columns.rs",
				"Element/Mountain/Configuration/Generated/Rest/Filters.rs",
				"Element/Mountain/Configuration/Generated/Rest/Listeners.rs",
				"Element/Mountain/Configuration/Generated/Rest/Indexes.rs",
				"Element/Mountain/Configuration/Generated/Rest/Settlement.rs",
			],

			Renderer:"Raw",

			Effect:"Fold, expand and fold the registry set until it settles, then write the settled tables and receipt",

			Gate:"MountainSourceGeneratedCheck",

			Verb:"",
		},
		Generator {
			ID:"Maintain.Build.Mountain.Commands",

			Owner:"Maintain",

			Producer:"Model from Knowledge.redb",

			Source:"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Fact/Commands/Fn.rs",

			Version:"1.0.0",

			Schema:"Land.Mountain.Commands/1",

			Certificate:"",

			Regen:"cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Legacy",

			Model:"Rest::Fact::Commands::Row rows",

			Inputs:&["Target/Knowledge.redb#Contract.Command"],

			Outputs:&[
				"Element/Mountain/Configuration/Generated/Rest/Commands.rs",
			],

			Renderer:"Raw",

			Effect:"Write the command table",

			Gate:"MountainSourceGeneratedCheck",

			Verb:"",
		},
		Generator {
			ID:"Maintain.Build.Mountain.Tauri",

			Owner:"Maintain",

			Producer:"Mountain Build",

			Source:"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Tauri/Configure_Tauri.rs",

			Version:"1.0.0",

			Schema:"Land.Mountain.Tauri/1",

			Certificate:"",

			Regen:"cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy:"Mixed",

			Certificate_Policy:"GateOnly",

			Status:"Legacy",

			Model:"Element/Mountain/tauri.conf.json plus the Sky static application tree",

			Inputs:&[
				"Element/Mountain/tauri.conf.json",
				"Element/Mountain/tauri.conf.json",
				"Element/Mountain/Cargo.toml",
				"Element/Sky/Target/Static",
			],

			Outputs:&[
				"Element/Mountain/tauri.conf.json",
				"Element/Sky/Target/Static/Application",
			],

			Renderer:"JSON",

			Effect:"Mutate the Tauri configuration for the active tier scheme and materialize the static application tree",

			Gate:"MountainSourceGeneratedCheck",

			Verb:"",
		},
		Generator {
			ID:"Maintain.Derive.Implementation",

			Owner:"Maintain",

			Producer:"Maintain Implementation",

			Source:"Element/Maintain/Configuration/Source/Derive/Implementation.rs",

			Version:"1.0.0",

			Schema:"Land.ImplementationState/1",

			Certificate:"",

			Regen:"cargo run -q -p Maintain -- Implementation",

			Policy:"BuildOnly",

			Certificate_Policy:"GateOnly",

			Status:"Registered",

			Model:"Land.ImplementationState/1 static snapshot derived from Rest facts, Water Generated/Override Surfaces, RPC/Route/MainContext, HandlerRegistry, EffectClaims, ReverseRoutes, TrackModel, Relay.ts, Channel/SkyEvent, SkyChannels and Rest surfaces/proxies",

			Inputs:&[
				"Target/Knowledge.redb#Contract.Channel",
				"Target/Knowledge.redb#Contract.Proxy",
				"Target/Knowledge.redb#Contract.Schema",
				"Target/Knowledge.redb#Contract.Service",
				"Element/Mountain/Configuration/Generated/Water/Surfaces.rs",
				"Element/Mountain/Configuration/Override/Water/Surfaces.rs",
				"Element/Mountain/Configuration/Generated/Water/RPC.rs",
				"Element/Mountain/Configuration/Generated/Water/Route.rs",
				"Element/Cocoon/Configuration/Generated/MainContext.ts",
				"Element/Mountain/Configuration/Source/IPC/Generated/HandlerRegistry.rs",
				"Element/Mountain/Configuration/Generated/Rest/EffectClaims.rs",
				"Element/Cocoon/Source/Protocol/Generated/ReverseRoutes.ts",
				"Element/Mountain/Configuration/Generated/Rest/TrackModel.rs",
				"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",
				"Element/Common/Configuration/Source/Workbench/IPC/SkyEvent.rs",
				"Element/Sky/Source/Function/Generated/SkyChannels.ts",
			],

			Outputs:&["Target/Knowledge.redb#DerivedImplementationState"],

			Renderer:"JSON",

			Effect:"Publish the static implementation-state snapshot as typed Derived::ImplementationState rows in Target/Knowledge.redb",

			Gate:"ImplementationStateCheck",

			Verb:"",
		},
		Generator {
			ID:"Water.Emit.Emit",

			Owner:"Water",

			Producer:"Water",

			Source:"Element/Water/Emit/Source/Stage/Emit.rs",

			Version:"1.0.0",

			Schema:"Land.Water.Emit.Emit/1",

			Certificate:"",

			Regen:"cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Legacy",

			Model:"Water Core::Surface::Table, Flow::RouteState, Map rows and Dictionary",

			Inputs:&[
				"Element/Water/Target/Map/Mountain.json",
				"Element/Water/Target/Dictionary.json",
				"Element/Water/Target/RouteState.json",
				"Element/Water/Target/Shortcuts.json",
				"Element/Water/Target/Protocol.json",
			],

			Outputs:&[
				"Element/Mountain/Configuration/Generated/Water",
				"Element/Mountain/Configuration/Override/Water",
			],

			Renderer:"Quote",

			Effect:"Write the Mountain generated and override surface trees after the product boundary gate",

			Gate:"WaterEmitCheck",

			Verb:"",
		},
		Generator {
			ID:"Water.Emit.Cocoon",

			Owner:"Water",

			Producer:"Water",

			Source:"Element/Water/Emit/Source/Protocol/Cocoon.rs",

			Version:"1.0.0",

			Schema:"Land.Water.Emit.Cocoon/1",

			Certificate:"",

			Regen:"cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Legacy",

			Model:"Water Protocol.json, Policy.json, Harness/Events.json and RouteState rows",

			Inputs:&[
				"Element/Water/Target/Protocol.json",
				"Element/Water/Target/Policy.json",
				"Element/Water/Target/Harness/Events.json",
				"Element/Water/Target/RouteState.json",
			],

			Outputs:&["Element/Cocoon/Configuration/Generated/MainContext.ts"],

			Renderer:"tsrs",

			Effect:"Write the Cocoon MainContext protocol table",

			Gate:"WaterEmitCheck",

			Verb:"",
		},
		Generator {
			ID:"Water.Emit.Vine",

			Owner:"Water",

			Producer:"Water",

			Source:"Element/Water/Emit/Source/Protocol/Vine.rs",

			Version:"1.0.0",

			Schema:"Land.Water.Emit.Vine/1",

			Certificate:"",

			Regen:"cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Legacy",

			Model:"Water RPC rows plus the extHost.protocol.ts shape methods",

			Inputs:&[
				"Element/Water/Target/Protocol.json",
				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.protocol.ts",
			],

			Outputs:&[
				"Element/Vine/Configuration/Generated/RPC.rs",
				"Element/Vine/Configuration/Generated/Module.rs",
				"Element/Vine/Configuration/Generated/Water.proto",
			],

			Renderer:"Quote",

			Effect:"Write the Vine gRPC proto and handler tree",

			Gate:"WaterEmitCheck",

			Verb:"",
		},
		Generator {
			ID:"Water.Emit.SurfaceTree",

			Owner:"Water",

			Producer:"Water",

			Source:"Element/Water/Emit/Source/Surface/SurfaceTree.rs",

			Version:"1.0.0",

			Schema:"Land.Water.Emit.SurfaceTree/1",

			Certificate:"",

			Regen:"cargo run -p Maintain -- Build --Profile debug-mountain",

			Policy:"DirectiveOnly",

			Certificate_Policy:"DirectiveOnly",

			Status:"Legacy",

			Model:"Water Core::Surface::Table and Tables (Policy, Shortcuts, UI and Protocol rows)",

			Inputs:&[
				"Element/Water/Target/SurfaceTable.json",
				"Element/Water/Target/Policy.json",
				"Element/Water/Target/Shortcuts.json",
				"Element/Water/Target/UI.json",
				"Element/Water/Target/Protocol.json",
			],

			Outputs:&[],

			Renderer:"tsrs",

			Effect:"Write per-Element typed surface tables through Write_Element when an Element is declared; Elements() is empty at HEAD, so no outputs are registered",

			Gate:"WaterEmitCheck",

			Verb:"",
		},
		Generator {
			ID:"Maintain.Codegen.DTO",

			Owner:"Maintain",

			Producer:"Maintain Codegen DTO",

			Source:"Element/Maintain/Codegen/Source/Generator/DTO/Fn.rs",

			Version:"1.0.0",

			Schema:"Land.Codegen.DTO/1",

			Certificate:"Element/Sky/Source/Generated/DTO/Certificate.json",

			Regen:"cargo run -q -p Maintain -- Codegen DTO",

			Policy:"Mixed",

			Certificate_Policy:"Canonical",

			Status:"Migrated",

			Model:"Derive::DTO::Project projected to Syntactic::TypeScript::Model::{Type_Decl,Import_Decl} and quote! aliases over the typed Derive::DTO::Manifest tables (Family, Mapped, Pending, Allow), folded with Contract::{Derive,Render} (typed schema in Contract/Facts.rs) for the cross-language contract codecs",

			Inputs:&[
				"Element/Maintain/Derive/Source/DTO/Manifest.rs",
				"Element/Maintain/Derive/Source/DTO/Manifest",
				"Element/Common/Configuration/Source",
				"Element/Mountain/Configuration/Source",
				"Element/Maintain/Codegen/Source/Contract.rs",
				"Element/Maintain/Codegen/Source/Contract",
				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.protocol.ts",
				"Dependency/Microsoft/Dependency/Editor/src/vs/platform/accessibility/common/accessibility.ts",
				"Element/Common/Configuration/Source/Services/Project/Storage/DTO/StorageEntry.rs",
				"Element/Common/Configuration/Source/Services/Project/Storage/DTO/StorageChangeEvent.rs",
				"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Dispatch/Sky/Fn.rs",
			],

			Outputs:&[
				"Element/Sky/Source/Generated/DTO",
				"Element/Mountain/Configuration/Generated/DTO",
				"Element/Sky/Source/Generated/DTO/Certificate.json",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Shared.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/StatusBar.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/SourceControl.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Storage.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Terminal.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Task.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Debug.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Notebook.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Comments.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Webview.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Authentication.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Telemetry.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/TreeView.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Output.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Configuration.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Workspace.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Chat.ts",
				"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Testing.ts",
				"Element/Common/Configuration/Source/Generated/Contract/CrossLanguage.rs",
				"Element/Common/Configuration/Source/Generated/Contract.rs",
				"Target/Knowledge.redb#DerivedCrossLanguage",
			],

			Renderer:"tsrs",

			Effect:"Emit the Sky TypeScript DTO declarations and Mountain Rust DTO aliases plus the folded cross-language contract codecs (shared runtime module, one module per contract family and the compatibility barrel) when their bytes differ, certify the combined domain in one DTO certificate, and publish typed CrossLanguage rows to Target/Knowledge.redb",

			Gate:"DTOParity",

			Verb:"DTO",
		},
		Generator {
			ID:"Maintain.Codegen.MainThreadProtocol",

			Owner:"Maintain",

			Producer:"Maintain Codegen MainThreadProtocol",

			Source:"Element/Maintain/Codegen/Source/Generator/MainThreadProtocol.rs",

			Version:"1.0.0",

			Schema:"Land.MainThreadProtocolTable/1",

			Certificate:"",

			Regen:"cargo run -q -p Maintain -- Codegen MainThreadProtocol",

			Policy:"Mixed",

			Certificate_Policy:"GateOnly",

			Status:"Registered",

			Model:"Rest protocol fact Target/Knowledge.redb#Upstream.VSCodeProtocol plus the typed Codegen::Generator::MainThreadProtocol::Policy owner (wire overrides, legacy rows, reviewed shapes, ownership rules, payload mappings)",

			Inputs:&[
				"Target/Knowledge.redb#Upstream.VSCodeProtocol",
				"Element/Maintain/Codegen/Source/Generator/MainThreadProtocol/Policy.rs",
			],

			Outputs:&[
				"Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts",
				"Target/Knowledge.redb#DerivedMainThreadProtocol",
			],

			Renderer:"tsrs",

			Effect:"Emit the Cocoon MainThread wire, ownership and parameter-shape table from Rest protocol facts and authored policy when bytes differ",

			Gate:"CodegenCheck",

			Verb:"MainThreadProtocol",
		},
		Generator {
			ID:"Maintain.Codegen.Endpoint",

			Owner:"Maintain",

			Producer:"Maintain Codegen Endpoint",

			Source:"Element/Maintain/Codegen/Source/Generator/Endpoint.rs",

			Version:"1.0.0",

			Schema:"Land.Codegen.Endpoint/1",

			Certificate:"",

			Regen:"cargo run -q -p Maintain -- Codegen Endpoint",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Registered",

			Model:"Common::Endpoint::Table::Rows validated by Common::Endpoint::Validate::Fn",

			Inputs:&[
				"Element/Common/Configuration/Source/Endpoint/Table.rs",
				"Element/Common/Configuration/Source/Endpoint/Row.rs",
				"Element/Common/Configuration/Source/Endpoint/Validate.rs",
			],

			Outputs:&[
				"Element/Common/Configuration/Source/Generated/Endpoint.rs",
				"Element/Common/TypeScript/Generated/Endpoint.ts",
				"Element/Common/TypeScript/Generated/Endpoint/Constants.ts",
			],

			Renderer:"Raw",

			Effect:"Emit the Rust and TypeScript fixed-endpoint constants from the Common endpoint table when their bytes differ",

			Gate:"CodegenCheck",

			Verb:"Endpoint",
		},
		Generator {
			ID:"Maintain.Codegen.SkyBridgeAdapters",

			Owner:"Maintain",

			Producer:"Maintain Codegen SkyBridgeAdapters",

			Source:"Element/Maintain/Codegen/Source/Generator/SkyBridgeAdapters.rs",

			Version:"1.0.0",

			Schema:"Land.SkyBridgeAdapters/1",

			Certificate:"",

			Regen:"cargo run -q -p Maintain -- Codegen SkyBridgeAdapters",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Registered",

			Model:"Rest vscode-protocol facts joined with typed Store::Derived MainThreadProtocol rows (Target/Knowledge.redb#DerivedMainThreadProtocol) and the authored SkyBridgeAdaptersPolicy manifest",

			Inputs:&[
				"Target/Knowledge.redb#Upstream.VSCodeProtocol",
				"Target/Knowledge.redb#DerivedMainThreadProtocol",
				"Element/Maintain/Configuration/Codegen/SkyBridgeAdaptersPolicy.json",
				"Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts",
			],

			Outputs:&[
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Shared.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/MethodRows.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Diagnostics.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/SCM.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/LanguageFeatures.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Commands.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Dialogs.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Messages.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Decorations.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/EditorAndOutput.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/EditorOperations.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Debug.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Testing.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Task.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/Terminal.ts",
				"Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/WebView.ts",
			],

			Renderer:"tsrs",

			Effect:"Render the typed Sky bridge adapter modules (shared runtime, method rows, one module per family and the compatibility barrel; registration tables, DTO decoders, handle map and owner/origin guards) from facts, protocol rows and policy when bytes differ",

			Gate:"CodegenCheck",

			Verb:"SkyBridgeAdapters",
		},
		Generator {
			ID:"Maintain.Codegen.DiagnosticRegistry",

			Owner:"Maintain",

			Producer:"Maintain Codegen DiagnosticRegistry",

			Source:"Element/Maintain/Codegen/Source/Generator/DiagnosticRegistry.rs",

			Version:"1.0.0",

			Schema:"Land.Codegen.DiagnosticRegistry/1",

			Certificate:"",

			Regen:"cargo run -q -p Maintain -- Codegen DiagnosticRegistry",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Registered",

			Model:"Hosted::Diagnostic::CodeRegistry authored rows rendered to TypeScript",

			Inputs:&["Substrate/Hosted/Source/Diagnostic/CodeRegistry.rs"],

			Outputs:&[
				"Element/Common/TypeScript/Function/DiagnosticRegistry.ts",
			],

			Renderer:"tsrs",

			Effect:"Emit the generated TypeScript diagnostic code registry from the Hosted authored rows when bytes differ",

			Gate:"CodegenCheck",

			Verb:"DiagnosticRegistry",
		},
		Generator {
			ID:"Maintain.Codegen.EnvironmentRegistry",

			Owner:"Maintain",

			Producer:"Maintain Codegen EnvironmentRegistry",

			Source:"Element/Maintain/Codegen/Source/Generator/EnvironmentRegistry.rs",

			Version:"1.0.0",

			Schema:"Land.Codegen.EnvironmentRegistry/1",

			Certificate:"",

			Regen:"cargo run -q -p Maintain -- Codegen EnvironmentRegistry",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Registered",

			Model:"Hosted::Environment::Registry::Rows projected through Hosted::Environment::Render to typed Rust and TypeScript accessors",

			Inputs:&[
				"Substrate/Hosted/Source/Environment/Registry.rs",
				"Substrate/Hosted/Source/Environment/Render.rs",
			],

			Outputs:&[
				"Substrate/Hosted/Source/Environment/Typed.rs",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Reader.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Hosted.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Store.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Console.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/OTel.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Mist.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Cache.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Mountain.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Maintain.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Grove.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/OS.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Air.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Node.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Test.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Cocoon.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Wind.ts",
				"Element/Common/TypeScript/Generated/EnvironmentRegistry/Rest.ts",
			],

			Renderer:"Raw",

			Effect:"Emit the typed Rust and TypeScript environment accessor projections from the Hosted registry when their bytes differ",

			Gate:"CodegenCheck",

			Verb:"EnvironmentRegistry",
		},
		Generator {
			ID:"Maintain.Codegen.URISchemeRegistry",

			Owner:"Maintain",

			Producer:"Maintain Codegen URISchemeRegistry",

			Source:"Element/Maintain/Codegen/Source/Generator/URISchemeRegistry.rs",

			Version:"1.0.0",

			Schema:"Land.Codegen.URISchemeRegistry/1",

			Certificate:"",

			Regen:"cargo run -q -p Maintain -- Codegen URISchemeRegistry",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Registered",

			Model:"Common::URI::Scheme::Table::Rows validated by Common::URI::Scheme::Validate::Table",

			Inputs:&[
				"Element/Common/Configuration/Source/URI/Scheme/Table.rs",
				"Element/Common/Configuration/Source/URI/Scheme/Row.rs",
				"Element/Common/Configuration/Source/URI/Scheme/Validate.rs",
			],

			Outputs:&[
				"Element/Common/Configuration/Source/Generated/URISchemeRegistry.rs",
				"Element/Common/TypeScript/Generated/URISchemeRegistry.ts",
				"Element/Common/TypeScript/Generated/URISchemeRegistry/Constants.ts",
			],

			Renderer:"Raw",

			Effect:"Emit the Rust and TypeScript URI-scheme registry projections from the Common scheme table when their bytes differ",

			Gate:"CodegenCheck",

			Verb:"URISchemeRegistry",
		},
		Generator {
			ID:"Maintain.Codegen.TerminalRegistry",

			Owner:"Maintain",

			Producer:"Maintain Codegen TerminalRegistry",

			Source:"Element/Maintain/Codegen/Source/Generator/TerminalRegistry.rs",

			Version:"1.0.0",

			Schema:"Land.Codegen.TerminalRegistry/1",

			Certificate:"",

			Regen:"cargo run -q -p Maintain -- Codegen TerminalRegistry",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Registered",

			Model:"Common::Terminal::Table rows validated by Common::Terminal::Validate::Table",

			Inputs:&[
				"Element/Common/Configuration/Source/Terminal/Table.rs",
				"Element/Common/Configuration/Source/Terminal/Shell.rs",
				"Element/Common/Configuration/Source/Terminal/Profile.rs",
				"Element/Common/Configuration/Source/Terminal/DefaultStep.rs",
				"Element/Common/Configuration/Source/Terminal/Environment.rs",
				"Element/Common/Configuration/Source/Terminal/OSC.rs",
				"Element/Common/Configuration/Source/Terminal/PTY.rs",
				"Element/Common/Configuration/Source/Terminal/Persistence.rs",
				"Element/Common/Configuration/Source/Terminal/Validate.rs",
			],

			Outputs:&[
				"Element/Common/Configuration/Source/Generated/TerminalRegistry.rs",
				"Element/Common/TypeScript/Generated/TerminalRegistry.ts",
				"Element/Common/TypeScript/Generated/TerminalRegistry/Constants.ts",
			],

			Renderer:"Raw",

			Effect:"Emit the Rust and TypeScript terminal registry projections from the Common terminal table when their bytes differ",

			Gate:"CodegenCheck",

			Verb:"TerminalRegistry",
		},
		Generator {
			ID:"Maintain.Codegen.ValueConverters",

			Owner:"Maintain",

			Producer:"Maintain Codegen ValueConverters",

			Source:"Element/Maintain/Codegen/Source/Generator/ValueConverters.rs",

			Version:"1.0.0",

			Schema:"Land.Codegen.ValueConverters/1",

			Certificate:"",

			Regen:"cargo run -q -p Maintain -- Codegen ValueConverters",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Registered",

			Model:"Common::Value::Converter::Table rows validated against the derived Common DTO project and the pinned upstream TypeScript declarations",

			Inputs:&[
				"Element/Common/Configuration/Source/Value/Converter/Table.rs",
				"Element/Common/Configuration/Source/Value/Converter/Field.rs",
				"Element/Common/Configuration/Source/Value/Converter/Row.rs",
				"Element/Common/Configuration/Source/Value/Converter/Transform.rs",
				"Element/Common/Configuration/Source/Value/Converter/Kind.rs",
				"Element/Common/Configuration/Source/Value/Converter/Validate.rs",
				"Element/Maintain/Derive/Source/DTO/Manifest/Family.rs",
				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/position.ts",
				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/range.ts",
				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/selection.ts",
				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/location.ts",
				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/textEdit.ts",
				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/diagnostic.ts",
				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/markdownString.ts",
				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHostTypes/notebooks.ts",
				"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/contrib/debug/common/debugProtocol.d.ts",
			],

			Outputs:&[
				"Element/Common/Configuration/Source/Generated/ValueConverters.rs",
				"Element/Common/TypeScript/Generated/ValueConverters.ts",
				"Element/Common/TypeScript/Generated/ValueConverters/Shared.ts",
				"Element/Common/TypeScript/Generated/ValueConverters/Position.ts",
				"Element/Common/TypeScript/Generated/ValueConverters/Range.ts",
				"Element/Common/TypeScript/Generated/ValueConverters/Selection.ts",
				"Element/Common/TypeScript/Generated/ValueConverters/Location.ts",
				"Element/Common/TypeScript/Generated/ValueConverters/TextEdit.ts",
				"Element/Common/TypeScript/Generated/ValueConverters/Diagnostic.ts",
				"Element/Common/TypeScript/Generated/ValueConverters/MarkdownString.ts",
				"Element/Common/TypeScript/Generated/ValueConverters/NotebookRange.ts",
				"Element/Common/TypeScript/Generated/ValueConverters/DebugThread.ts",
				"Element/Common/TypeScript/Generated/ValueConverters/DebugStackFrame.ts",
			],

			Renderer:"Raw",

			Effect:"Emit the Rust wire converters and TypeScript upstream value converters from the Common value-type conversion table when their bytes differ",

			Gate:"CodegenCheck",

			Verb:"ValueConverters",
		},
		Generator {
			ID:"Maintain.Codegen.ObjectOwnership",

			Owner:"Maintain",

			Producer:"Maintain Codegen ObjectOwnership",

			Source:"Element/Maintain/Codegen/Source/Generator/ObjectOwnership.rs",

			Version:"1.0.0",

			Schema:"Land.Codegen.ObjectOwnership/1",

			Certificate:"",

			Regen:"cargo run -q -p Maintain -- Codegen ObjectOwnership",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Registered",

			Model:"Common::ObjectOwnership::Table::Rows validated by Common::ObjectOwnership::Validate::Table and rendered through Common::ObjectOwnership::Render",

			Inputs:&[
				"Element/Common/Configuration/Source/ObjectOwnership/Table.rs",
				"Element/Common/Configuration/Source/ObjectOwnership/Row.rs",
				"Element/Common/Configuration/Source/ObjectOwnership/Validate.rs",
				"Element/Common/Configuration/Source/ObjectOwnership/Render.rs",
			],

			Outputs:&[
				"Element/Common/Configuration/Source/Generated/ObjectOwnership.rs",
				"Element/Common/TypeScript/Generated/ObjectOwnership.ts",
			],

			Renderer:"Raw",

			Effect:"Emit the Rust and TypeScript per-object ownership projections from the Common object-ownership table when their bytes differ",

			Gate:"CodegenCheck",

			Verb:"ObjectOwnership",
		},
		Generator {
			ID:"Maintain.Codegen.PathLayout",

			Owner:"Maintain",

			Producer:"Maintain Codegen PathLayout",

			Source:"Element/Maintain/Codegen/Source/Generator/PathLayout.rs",

			Version:"1.0.0",

			Schema:"Land.Codegen.PathLayout/1",

			Certificate:"",

			Regen:"cargo run -q -p Maintain -- Codegen PathLayout",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Registered",

			Model:"Common::Profile::Layout::Table::Rows::All validated by Common::Profile::Layout::Validate::Fn and rendered through Common::Profile::Layout::Project::Fn",

			Inputs:&[
				"Element/Common/Configuration/Source/Domain/Profile/Layout/Table.rs",
				"Element/Common/Configuration/Source/Domain/Profile/Layout/Row.rs",
				"Element/Common/Configuration/Source/Domain/Profile/Layout/Resolve.rs",
				"Element/Common/Configuration/Source/Domain/Profile/Layout/Validate.rs",
				"Element/Common/Configuration/Source/Domain/Profile/Layout/Project.rs",
			],

			Outputs:&["Element/Common/TypeScript/Generated/PathLayout.ts"],

			Renderer:"Raw",

			Effect:"Emit the TypeScript path-layout projection from the Common path-layout table when its bytes differ",

			Gate:"CodegenCheck",

			Verb:"PathLayout",
		},
		Generator {
			ID:"Maintain.Codegen.EnvironmentDescriptor",

			Owner:"Maintain",

			Producer:"Maintain Codegen EnvironmentDescriptor",

			Source:"Element/Maintain/Codegen/Source/Generator/EnvironmentDescriptor.rs",

			Version:"1.0.0",

			Schema:"Land.Codegen.EnvironmentDescriptor/1",

			Certificate:"",

			Regen:"cargo run -q -p Maintain -- Codegen EnvironmentDescriptor",

			Policy:"CheckedIn",

			Certificate_Policy:"GateOnly",

			Status:"Registered",

			Model:"Mountain EnvironmentDescriptor::{Schema, Project} compiled directly and rendered through the Mountain Project::Fn over Common::Profile::Layout",

			Inputs:&[
				"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Utilities/Path/EnvironmentDescriptor/Schema.rs",
				"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Utilities/Path/EnvironmentDescriptor/Resolve.rs",
				"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Utilities/Path/EnvironmentDescriptor/Project.rs",
				"Element/Common/Configuration/Source/Domain/Profile/Layout/Table.rs",
				"Element/Common/Configuration/Source/Domain/Profile/Layout/Storage.rs",
			],

			Outputs:&[
				"Element/Common/TypeScript/Generated/EnvironmentDescriptor.ts",
			],

			Renderer:"Raw",

			Effect:"Emit the TypeScript environment-descriptor projection from the Mountain descriptor schema and Common path layout when its bytes differ",

			Gate:"CodegenCheck",

			Verb:"EnvironmentDescriptor",
		},
	];

	ROWS
}

/// Every catalog derivation in `Catalog::All` order.
pub fn Derivations() -> &'static [Derivation] {
	static ROWS:&[Derivation] = &[
		Derivation {
			ID:"Maintain.FactKeys",

			Version:"1",

			Description:"Derived SCM and language-feature key tables plus certificate",

			Verb:"FactKeys",

			Section:Section::Artifacts,

			Artifact_Order:Some(1),

			Ledger:Ledger_Row {
				ID:"Maintain.Derive.FactKeys",

				Domain:"Maintain",

				Producer:"Maintain FactKeys",

				Source:"Element/Maintain/Derive/Source/FactKeys/Compute.rs",

				Version:"1.0.0",

				Schema:"Land.Certificate/1",

				Certificate:"Element/Mountain/Configuration/Generated/Fact/Keys.certificate.json",

				Inputs:&[
					"Target/Knowledge.redb#Upstream.VSCodeProtocol",
					"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/LanguageFeatures/Routing/Route.rs",
				],

				Outputs:&[
					"Element/Mountain/Configuration/Generated/Fact/Keys.rs",
					"Element/Mountain/Configuration/Generated/Fact/Keys.certificate.json",
				],

				Regen:"cargo run -q -p Maintain -- FactKeys",

				Policy:"CheckedIn",

				Certificate_Policy:"Canonical",

				Gate:"fact-keys",
			},
		},
		Derivation {
			ID:"Maintain.KnowledgeDCE",

			Version:"knowledge-dce/5",

			Description:"Knowledge-driven per-profile/overlay DCE plan, certificate and dispatch helper",

			Verb:"KnowledgeDCE",

			Section:Section::Artifacts,

			Artifact_Order:Some(2),

			Ledger:Ledger_Row {
				ID:"Maintain.KnowledgeDCE",

				Domain:"Maintain",

				Producer:"Maintain KnowledgeDCE",

				Source:"Element/Maintain/Configuration/Source/KnowledgeDCE/Run.rs",

				Version:"5.0.0",

				Schema:"Land.Certificate/1",

				Certificate:".config/land/generated/knowledge-dce/Certificate.json",

				Inputs:&[
					".config/land/generated/Profile_Descriptors.rs",
					".config/land/generated/profiles",
					"Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs",
					"Target/Knowledge.redb#Upstream.FactScan",
					"Element/Wind/Source/Configuration/Route/Value/Overlays.ts",
					"Element/Wind/Source/IPC/Channel.ts",
					"Element/Wind/Source/IPC/ChannelRouteMap.ts",
					"Element/Wind/Source/Service/TauriMainProcessService/Tier/_IsMountainOwnedRoute.ts",
					"Element/Wind/Source/Shim/Type/ShimLevel.ts",
					"Element/Wind/Source/Utility/Tier.ts",
				],

				Outputs:&[
					".config/land/generated/knowledge-dce/Certificate.json",
					"Element/Wind/Source/Service/TauriMainProcessService/Tier/Generated/RouteDispatch.ts",
					"Target/Knowledge.redb#DerivedKnowledgeDCEPlan",
					"Target/Knowledge.redb#DerivedKnowledgeDCEState",
				],

				Regen:"cargo run -q -p Maintain -- KnowledgeDCE",

				Policy:"Mixed",

				Certificate_Policy:"Canonical",

				Gate:"knowledge-dce",
			},
		},
		Derivation {
			ID:"Maintain.ServiceGraph",

			Version:"1",

			Description:"Static workbench DI, service bag and Tauri state graph",

			Verb:"ServiceGraph",

			Section:Section::Artifacts,

			Artifact_Order:Some(10),

			Ledger:Ledger_Row {
				ID:"Maintain.ServiceGraph",

				Domain:"Maintain",

				Producer:"Maintain ServiceGraph",

				Source:"Element/Maintain/Configuration/Source/Derivation/ServiceGraph.rs",

				Version:"1",

				Schema:"Land.Certificate/1",

				Certificate:"",

			Inputs:&[
				"Dependency/Microsoft/Dependency/Editor/src",
				"Element/Sky/Source",
				"Element/Wind/Source",
				"Element/Mountain/Configuration/Source",
				"Target/Knowledge.redb#Contract.Service",
				"Target/Knowledge.redb#Foundation.Consumer",
				"Element/Rest/Generated/Fact",
			],

				Outputs:&[],

				Regen:"cargo run -q -p Maintain -- ServiceGraph",

				Policy:"DirectiveOnly",

				Certificate_Policy:"DirectiveOnly",

				Gate:"service-graph",
			},
		},
		Derivation {
			ID:"Maintain::FeatureMatrix",

			Version:"feature-matrix/2",

			Description:"Thin feature-gate x VS Code knowledge view over the canonical FeatureCore graph and certificate",

			Verb:"FeatureMatrix",

			Section:Section::Artifacts,

			Artifact_Order:Some(5),

			Ledger:Ledger_Row {
				ID:"Maintain.FeatureMatrix",

				Domain:"Maintain",

				Producer:"Maintain FeatureMatrix",

				Source:"Element/Maintain/Configuration/Source/FeatureMatrix/Derive.rs",

				Version:"feature-matrix/2",

				Schema:"Land.Certificate/1",

				Certificate:".config/land/generated/feature-matrix/Certificate.json",

				Inputs:&[
					".config/land/profiles.toml",
					".config/land/generated/pairings.toml",
					".config/land/generated/Profile_Descriptors.rs",
					"Element/Mountain/Cargo.toml",
					".config/land/generated/profiles",
					"Element/Maintain/Configuration/Source/FeatureCore",
					"Element/Maintain/FeatureCore/Source",
					"Element/Maintain/Configuration/Source/FeatureMatrix",
					"Element/Mountain/Configuration/Source",
					"Target/Knowledge.redb#Upstream.VSCodeAPI",
				],

				Outputs:&[
					".config/land/generated/feature-matrix/Certificate.json",
				],

				Regen:"cargo run -q -p Maintain -- FeatureMatrix",

				Policy:"CheckedIn",

				Certificate_Policy:"Canonical",

				Gate:"FeatureMatrixCheck",
			},
		},
		Derivation {
			ID:"Maintain.FeatureCore",

			Version:"feature-core/3",

			Description:"Unified feature core and graph owner: canonical feature/capability registry, per-profile snapshots, FeatureGraph redb rows and generated runtime table/defines",

			Verb:"FeatureCore",

			Section:Section::Artifacts,

			Artifact_Order:Some(6),

			Ledger:Ledger_Row {
				ID:"Maintain.FeatureCore",

				Domain:"Maintain",

				Producer:"Maintain FeatureCore",

				Source:"Element/Maintain/Configuration/Source/FeatureCore/Derive.rs",

				Version:"feature-core/3",

				Schema:"Land.Certificate/1",

				Certificate:".config/land/generated/feature-core/Certificate.json",

				Inputs:&[
					".config/land/profiles.toml",
					".config/land/generated/pairings.toml",
					".config/land/generated/Profile_Descriptors.rs",
					"Element/Mountain/Cargo.toml",
					"Element/Rest/Cargo.toml",
					"Element/Maintain/Cargo.toml",
					"Element/Air/Cargo.toml",
					".config/land/generated/profiles",
					"Element/Maintain/Configuration/Source/FeatureCore",
					"Element/Maintain/FeatureCore/Source",
				],

				Outputs:&[
					".config/land/generated/feature-core/Certificate.json",
					"Element/Mountain/Configuration/Generated/FeatureCore/Manifest.rs",
					"Element/Sky/Source/Generated/FeatureCore/Defines.ts",
					"Element/Common/TypeScript/Generated/FeatureCore/Capability.ts",
					"Element/Common/TypeScript/Generated/FeatureCore/Runtime.ts",
					"Target/Knowledge.redb#DerivedFeatureGraph",
				],

				Regen:"cargo run -q -p Maintain -- FeatureCore",

				Policy:"Mixed",

				Certificate_Policy:"Canonical",

				Gate:"FeatureCoreCheck",
			},
		},
		Derivation {
			ID:"Maintain.FeatureConformance",

			Version:"feature-conformance/2",

			Description:"Feature x strategy x flavor conformance view over the canonical FeatureCore graph: 96 profiles across Legacy/Reactor x 8 flavors, omission policy, parity, behavior-loss baseline and fork gate",

			Verb:"FeatureConformance",

			Section:Section::Artifacts,

			Artifact_Order:Some(7),

			Ledger:Ledger_Row {
				ID:"Maintain.FeatureConformance",

				Domain:"Maintain",

				Producer:"Maintain FeatureConformance",

				Source:"Element/Maintain/Configuration/Source/FeatureConformance/Derive.rs",

				Version:"feature-conformance/2",

				Schema:"Land.Certificate/1",

				Certificate:".config/land/generated/feature-conformance/Certificate.json",

				Inputs:&[
					".config/land/profiles.toml",
					".config/land/generated/pairings.toml",
					".config/land/generated/Profile_Descriptors.rs",
					"Element/Mountain/Cargo.toml",
					"Element/Rest/Cargo.toml",
					"Element/Maintain/Cargo.toml",
					"Element/Air/Cargo.toml",
					".config/land/generated/profiles",
					"Element/Maintain/Configuration/Source/FeatureCore",
					"Element/Maintain/FeatureCore/Source",
					"Element/Maintain/Configuration/Source/FeatureConformance",
					"Element/Maintain/Configuration/FeatureConformance/Baseline.rs",
				],

				Outputs:&[
					".config/land/generated/feature-conformance/Report.md",
					".config/land/generated/feature-conformance/Certificate.json",
				],

				Regen:"cargo run -q -p Maintain -- FeatureConformance",

				Policy:"CheckedIn",

				Certificate_Policy:"Canonical",

				Gate:"FeatureConformanceGate",
			},
		},
		Derivation {
			ID:"Store.Freeze.Platform",

			Version:"1",

			Description:"Platform flag freeze for the build target and resolved environment",

			Verb:"Derivations",

			Section:Section::Artifacts,

			Artifact_Order:Some(11),

			Ledger:Ledger_Row {
				ID:"Store.Freeze.Platform",

				Domain:"Store",

				Producer:"Store.Build.Freeze.Platform",

				Source:"Substrate/Store/Source/Build/Freeze/Platform/Derivation.rs",

				Version:"1",

				Schema:"Land.Certificate/1",

				Certificate:".config/land/generated/platform-freeze/Certificate.json",

				Inputs:&[
					"Dependency/Microsoft/Dependency/Editor/src/vs/base/common/platform.ts",
				],

				Outputs:&[
					".config/land/generated/platform-freeze/Certificate.json",
				],

				Regen:"cargo run -q -p Maintain -- Derivations Emit --Only Store.Freeze.Platform",

				Policy:"BuildOnly",

				Certificate_Policy:"Canonical",

				Gate:"derivations",
			},
		},
		Derivation {
			ID:"tools.tauri-surface",

			Version:"2",

			Description:"Tauri command/ACL/CSP/MIME surface, aggregate default artifacts and per-profile least-privilege capability/permission/CSP projection",

			Verb:"Tools",

			Section:Section::Artifacts,

			Artifact_Order:Some(4),

			Ledger:Ledger_Row {
				ID:"Maintain.Tools.TauriSurface",

				Domain:"Maintain",

				Producer:"Maintain Tools TauriSurface",

				Source:"Element/Maintain/Configuration/Source/Tools/TauriSurface.rs",

				Version:"1.0.0",

				Schema:"Land.Certificate/1",

				Certificate:"Element/Mountain/Configuration/Generated/Tauri/Certificate.json",

				Inputs:&[
					"Element/Mountain/Configuration/TauriSecurity.json",
					"Element/Mountain/Configuration/Source/Binary/Main/Entry/Window/Build.rs",
					"Element/Mountain/tauri.conf.json",
					"Element/Mountain/Configuration/Source",
					"Element/Sky/Source",
					"Element/Wind/Source",
					"Element/Rest/Configuration/Source",
					"Element/Common/Configuration/Source",
					"Element/Cocoon/Source",
					"Substrate/Hosted/Source/MIME/FromExtension.rs",
					".config/land/profiles.toml",
					".config/land/generated/pairings.toml",
					".config/land/generated/Profile_Descriptors.rs",
					".config/land/generated/profiles",
					"Element/Mountain/Cargo.toml",
					"Element/Maintain/Codegen/Source/Output/Tier/CargoFeatures.rs",
					"Element/Maintain/Codegen/Source/Output/Tier/Table/Capabilities.rs",
					"Element/Mountain/Configuration/Generated/Transport/Manifest.rs",
				],

				Outputs:&[
					"Element/Mountain/Configuration/Generated/Tauri/Security.rs",
					"Element/Mountain/Configuration/Generated/Tauri/SecurityProfiles.rs",
					"Element/Mountain/Configuration/Generated/Tauri/Certificate.json",
					"Element/Mountain/permissions/default.toml",
					"Element/Mountain/permissions/profiles",
					"Element/Mountain/capabilities",
				],

				Regen:"cargo run -q -p Maintain -- Tools TauriSurface Generate",

				Policy:"CheckedIn",

				Certificate_Policy:"Canonical",

				Gate:"tauri-surface",
			},
		},
		Derivation {
			ID:"tools.build-config",

			Version:"1",

			Description:"Build configuration validator rows",

			Verb:"Tools",

			Section:Section::Artifacts,

			Artifact_Order:Some(12),

			Ledger:Ledger_Row {
				ID:"tools.build-config",

				Domain:"Maintain",

				Producer:"Maintain Tools BuildConfig",

				Source:"Element/Maintain/Configuration/Source/Tools/Derive.rs",

				Version:"1",

				Schema:"Land.Certificate/1",

				Certificate:"",

				Inputs:&[
					".cargo/config.toml",
					"Cargo.toml",
					"Element/Mountain/tauri.conf.json",
					"Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/TauriConfigOverride.rs",
					"Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/Execute.rs",
					"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Tauri/Configure_Tauri.rs",
				],

				Outputs:&[],

				Regen:"cargo run -q -p Maintain -- Tools BuildConfig",

				Policy:"DirectiveOnly",

				Certificate_Policy:"DirectiveOnly",

				Gate:"build-config",
			},
		},
		Derivation {
			ID:"tools.nls",

			Version:"2",

			Description:"Localization validation rows and typed NLS package-bundle/locale projections (Rust and TypeScript)",

			Verb:"Tools",

			Section:Section::Artifacts,

			Artifact_Order:Some(13),

			Ledger:Ledger_Row {
				ID:"tools.nls",

				Domain:"Maintain",

				Producer:"Maintain Tools NLS",

				Source:"Element/Maintain/Configuration/Source/Tools/Derive.rs",

				Version:"2",

				Schema:"Land.Certificate/1",

				Certificate:"",

				Inputs:&[
					"Element/Rest/Target/Bundle",
					"Dependency/Microsoft/Dependency/Editor/build/lib/i18n.ts",
					"Dependency/Microsoft/Dependency/Editor/extensions/*/package.nls*.json",
					"Element/Maintain/Configuration/Source/Tools/NLS.rs",
					"Element/Maintain/Configuration/Source/Tools/NLS/Projection.rs",
					"Element/Maintain/Configuration/Source/Tools/Derive.rs",
					"Element/Common/Configuration/Source/Workbench/Localization/LocaleLabels.rs",
				],

				Outputs:&[
					"Element/Common/Configuration/Source/Generated/NLS/PackageBundles.rs",
					"Element/Common/Configuration/Source/Generated/NLS/Locales.rs",
					"Element/Sky/Source/Generated/NLS/PackageBundles.ts",
					"Element/Sky/Source/Generated/NLS/Locales.ts",
				],

				Regen:"cargo run -q -p Maintain -- Derivations Emit --Only tools.nls",

				Policy:"CheckedIn",

				Certificate_Policy:"GateOnly",

				Gate:"nls",
			},
		},
		Derivation {
			ID:"Maintain.Provenance",

			Version:"1",

			Description:"Generated-artifact provenance manifest: versions, schemas, regeneration commands and content digests",

			Verb:"Provenance",

			Section:Section::Artifacts,

			Artifact_Order:Some(14),

			Ledger:Ledger_Row {
				ID:"Maintain.Provenance",

				Domain:"Maintain",

				Producer:"Maintain Provenance",

				Source:"Element/Maintain/Configuration/Source/Provenance/Domain.rs",

				Version:"1",

				Schema:"Land.Provenance/1",

				Certificate:"",

				Inputs:&[
					"Element/Maintain/Configuration/Source/Registry.rs",
					"Element/Maintain/Configuration/Source/Registry",
					"Element/Maintain/Configuration/Source/Provenance",
				],

				Outputs:&[
					"Target/Knowledge.redb#DerivedProvenanceLedger",
				],

				Regen:"cargo run -q -p Maintain -- Provenance",

				Policy:"BuildOnly",

				Certificate_Policy:"GateOnly",

				Gate:"provenance",
			},
		},
		Derivation {
			ID:"Maintain.RestFacts",

			Version:"1",

			Description:"Rest fact snapshot derivation with freshness and auto-regeneration prelude",

			Verb:"Facts",

			Section:Section::Artifacts,

			Artifact_Order:Some(15),

			Ledger:Ledger_Row {
				ID:"Maintain.RestFacts",

				Domain:"Maintain",

				Producer:"Maintain.RestFacts",

				Source:"Element/Maintain/Configuration/Source/Derivation/RestFacts.rs",

				Version:"1",

				Schema:"Land.Certificate/1",

				Certificate:"",

				Inputs:&["Target/Knowledge.redb#Upstream.FactSnapshot"],

				Outputs:&[],

				Regen:"cargo build -p Rest --bin Rest; then run `Maintain Facts` (or `Rest.exe Fact` with working directory Element/Rest)",

				Policy:"DirectiveOnly",

				Certificate_Policy:"DirectiveOnly",

				Gate:"facts",
			},
		},
		Derivation {
			ID:"Maintain.ContributionGraph",

			Version:"contribution-graph/1",

			Description:"VS Code contribution graph with profile/feature liveness and generated tables",

			Verb:"ContributionGraph",

			Section:Section::Artifacts,

			Artifact_Order:Some(9),

			Ledger:Ledger_Row {
				ID:"Maintain.ContributionGraph",

				Domain:"Maintain",

				Producer:"Maintain ContributionGraph",

				Source:"Element/Maintain/Configuration/Source/ContributionGraph/Derive.rs",

				Version:"contribution-graph/1",

				Schema:"Land.Certificate/1",

				Certificate:".config/land/generated/contribution-graph/Certificate.json",

			Inputs:&[
				"Target/Knowledge.redb#Contract.Command",
				"Target/Knowledge.redb#Inventory.Menu",
				"Target/Knowledge.redb#Inventory.Keybinding",
				"Target/Knowledge.redb#Interface.ExtensionPoint",
				"Target/Knowledge.redb#Upstream.Contribution",
			],

			Outputs:&[
				"Element/Maintain/Configuration/Generated/ContributionGraph.rs",
					"Element/Maintain/Configuration/Generated/ContributionGraph.ts",
					"Element/Maintain/Configuration/Generated/ContributionGraphLiveness.ts",
					"Element/Rest/Configuration/Generated/ContributionLiveness.rs",
					".config/land/generated/contribution-graph/Certificate.json",
					"Target/Knowledge.redb#DerivedContributionGraphReport",
				],

				Regen:"cargo run -q -p Maintain -- ContributionGraph Emit",

				Policy:"Mixed",

				Certificate_Policy:"Canonical",

				Gate:"ContributionGraphCheck",
			},
		},
		Derivation {
			ID:"Maintain.Conformance",

			Version:"conformance/2",

			Description:"Canonical provenance certificate for the recorded Reactor conformance rows",

			Verb:"Derivations",

			Section:Section::Artifacts,

			Artifact_Order:Some(16),

			Ledger:Ledger_Row {
				ID:"Maintain.Conformance",

				Domain:"Maintain",

				Producer:"Maintain Conformance",

				Source:"Element/Maintain/Configuration/Source/Derivation/Conformance.rs",

				Version:"conformance/2",

				Schema:"Land.Certificate/1",

				Certificate:"Element/Mountain/Configuration/Source/IPC/ReactorConformance/Generated/Certificates.certificate.json",

				Inputs:&[
					"Element/Mountain/Configuration/Source/IPC/ReactorConformance/*.rs",
					"Element/Mountain/Configuration/Source/IPC/ReactorConformance/*/*.rs",
					"Substrate/Reactor/Source/Conformance.rs",
					"Substrate/Reactor/Source/Conformance/*.rs",
					"Target/Knowledge.redb#DerivedReactorConformanceCertificate",
				],

				Outputs:&[
					"Element/Mountain/Configuration/Source/IPC/ReactorConformance/Generated/Certificates.certificate.json",
				],

				Regen:"cargo run -q -p Maintain -- Derivations Emit --Only Maintain.Conformance",

				Policy:"CheckedIn",

				Certificate_Policy:"Canonical",

				Gate:"ConformanceGate",
			},
		},
		Derivation {
			ID:"Maintain.LanguageAssociations",

			Version:"language-associations/1",

			Description:"Derived VS Code language-association tables, aliases and built-in language ids",

			Verb:"LanguageAssociations",

			Section:Section::Artifacts,

			Artifact_Order:Some(17),

			Ledger:Ledger_Row {
				ID:"Maintain.LanguageAssociations",

				Domain:"Maintain",

				Producer:"Maintain LanguageAssociations",

				Source:"Element/Maintain/Configuration/Source/LanguageAssociations/Derive.rs",

				Version:"language-associations/1",

				Schema:"Land.Certificate/1",

				Certificate:"Element/Mountain/Configuration/Generated/Fact/LanguageAssociations.certificate.json",

				Inputs:&[
					"Target/Knowledge.redb#Upstream.Contribution",
					"Element/Mountain/Configuration/LanguageAssociations.json",
				],

				Outputs:&[
					"Element/Mountain/Configuration/Generated/Fact/LanguageAssociations.rs",
					"Element/Mountain/Configuration/Generated/Fact/LanguageAssociations.certificate.json",
				],

				Regen:"cargo run -q -p Maintain -- LanguageAssociations",

				Policy:"CheckedIn",

				Certificate_Policy:"Canonical",

				Gate:"LanguageAssociationsGate",
			},
		},
		Derivation {
			ID:"Maintain.AssetTables",

			Version:"asset-tables/2",

			Description:"Derived static asset MIME rows with cache/request policy flags and localized built-in theme tables",

			Verb:"AssetTables",

			Section:Section::Artifacts,

			Artifact_Order:Some(18),

			Ledger:Ledger_Row {
				ID:"Maintain.AssetTables",

				Domain:"Maintain",

				Producer:"Maintain AssetTables",

				Source:"Element/Maintain/Configuration/Source/AssetTables/Derive.rs",

				Version:"asset-tables/2",

				Schema:"Land.Certificate/1",

				Certificate:"Element/Mountain/Configuration/Generated/Asset/Tables.certificate.json",

				Inputs:&[
					"Substrate/Hosted/Source/MIME/FromExtension.rs",
					"Target/Knowledge.redb#Upstream.Contribution",
					"Dependency/Microsoft/Dependency/Editor/extensions/theme-abyss/package.nls.json",
					"Dependency/Microsoft/Dependency/Editor/extensions/theme-defaults/package.nls.json",
					"Dependency/Microsoft/Dependency/Editor/extensions/theme-kimbie-dark/package.nls.json",
					"Dependency/Microsoft/Dependency/Editor/extensions/theme-modern-icons/package.nls.json",
					"Dependency/Microsoft/Dependency/Editor/extensions/theme-monokai-dimmed/package.nls.json",
					"Dependency/Microsoft/Dependency/Editor/extensions/theme-monokai/package.nls.json",
					"Dependency/Microsoft/Dependency/Editor/extensions/theme-quietlight/package.nls.json",
					"Dependency/Microsoft/Dependency/Editor/extensions/theme-red/package.nls.json",
					"Dependency/Microsoft/Dependency/Editor/extensions/theme-seti/package.nls.json",
					"Dependency/Microsoft/Dependency/Editor/extensions/theme-solarized-dark/package.nls.json",
					"Dependency/Microsoft/Dependency/Editor/extensions/theme-solarized-light/package.nls.json",
					"Dependency/Microsoft/Dependency/Editor/extensions/theme-tomorrow-night-blue/package.nls.json",
				],

				Outputs:&[
					"Element/Mountain/Configuration/Generated/Asset/Tables.rs",
					"Element/Sky/Source/Generated/Asset/Themes.ts",
					"Element/Mountain/Configuration/Generated/Asset/Tables.certificate.json",
				],

				Regen:"cargo run -q -p Maintain -- AssetTables",

				Policy:"CheckedIn",

				Certificate_Policy:"Canonical",

				Gate:"AssetTablesGate",
			},
		},
		Derivation {
			ID:"Maintain.Codegen.DTO",

			Version:"dto/6",

			Description:"Common DTO Sky declarations and Mountain aliases derived from Rust DTO sources, plus the folded cross-language contract codecs (shared module, one module per contract family and compatibility barrel) and DTO certificate",

			Verb:"Codegen",

			Section:Section::Generators,

			Artifact_Order:None,

			Ledger:Ledger_Row {
				ID:"Maintain.Codegen.DTO",

				Domain:"Maintain",

				Producer:"Maintain Codegen DTO",

				Source:"Element/Maintain/Codegen/Source/Generator/DTO/Fn.rs",

				Version:"1.0.0",

				Schema:"Land.Codegen.DTO/1",

				Certificate:"Element/Sky/Source/Generated/DTO/Certificate.json",

				Inputs:&[
					"Element/Maintain/Derive/Source/DTO/Manifest.rs",
					"Element/Maintain/Derive/Source/DTO/Manifest",
					"Element/Common/Configuration/Source",
					"Element/Mountain/Configuration/Source",
					"Element/Maintain/Codegen/Source/Contract.rs",
					"Element/Maintain/Codegen/Source/Contract",
					"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.protocol.ts",
					"Dependency/Microsoft/Dependency/Editor/src/vs/platform/accessibility/common/accessibility.ts",
					"Element/Common/Configuration/Source/Services/Project/Storage/DTO/StorageEntry.rs",
					"Element/Common/Configuration/Source/Services/Project/Storage/DTO/StorageChangeEvent.rs",
					"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Dispatch/Sky/Fn.rs",
				],

				Outputs:&[
					"Element/Sky/Source/Generated/DTO",
					"Element/Mountain/Configuration/Generated/DTO",
					"Element/Sky/Source/Generated/DTO/Certificate.json",
					"Element/Common/TypeScript/Generated/Contract/CrossLanguage.ts",
					"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Shared.ts",
					"Element/Common/TypeScript/Generated/Contract/CrossLanguage/StatusBar.ts",
					"Element/Common/TypeScript/Generated/Contract/CrossLanguage/SourceControl.ts",
					"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Storage.ts",
					"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Terminal.ts",
					"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Task.ts",
					"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Debug.ts",
					"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Notebook.ts",
					"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Comments.ts",
					"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Webview.ts",
					"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Authentication.ts",
					"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Telemetry.ts",
					"Element/Common/TypeScript/Generated/Contract/CrossLanguage/TreeView.ts",
					"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Output.ts",
					"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Configuration.ts",
					"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Workspace.ts",
					"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Chat.ts",
					"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Testing.ts",
					"Element/Common/Configuration/Source/Generated/Contract/CrossLanguage.rs",
					"Element/Common/Configuration/Source/Generated/Contract.rs",
					"Target/Knowledge.redb#DerivedCrossLanguage",
				],

				Regen:"cargo run -q -p Maintain -- Codegen DTO",

				Policy:"Mixed",

				Certificate_Policy:"Canonical",

				Gate:"DTOParity",
			},
		},
		Derivation {
			ID:"Maintain.ReactorDescriptors",

			Version:"1",

			Description:"Derive and validate ReactorCommands/ReactorDomainCommands descriptor metadata from Common channel, Store vocabulary and authored row policy",

			Verb:"Gate",

			Section:Section::Artifacts,

			Artifact_Order:Some(20),

			Ledger:Ledger_Row {
				ID:"Maintain.ReactorDescriptors",

				Domain:"Maintain",

				Producer:"Maintain ReactorDescriptors",

				Source:"Element/Maintain/Configuration/Source/Derivation/ReactorDescriptors.rs",

				Version:"1",

				Schema:"Land.Certificate/1",

				Certificate:"",

				Inputs:&[
					"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",
					"Element/Common/Configuration/Source/Workbench/IPC/Channel/Priority/Priority.rs",
					"Substrate/Store/Source/Foundation/Vocabulary.rs",
					"Element/Mountain/Configuration/Source/IPC/ReactorCommands/Descriptor/Rows.rs",
					"Element/Mountain/Configuration/Source/IPC/ReactorDomainCommands/Descriptor/Rows.rs",
				],

				Outputs:&[],

				Regen:"cargo run -q -p Maintain -- Gate",

				Policy:"DirectiveOnly",

				Certificate_Policy:"DirectiveOnly",

				Gate:"ReactorDescriptorsCheck",
			},
		},
		Derivation {
			ID:"Maintain.CommandWire",

			Version:"command-wire/1",

			Description:"Typed Rust command-wire enums, row tables and wire() dispatch derived from Reactor descriptor rows and typed command enum declarations",

			Verb:"CommandWire",

			Section:Section::Artifacts,

			Artifact_Order:Some(19),

			Ledger:Ledger_Row {
				ID:"Maintain.CommandWire",

				Domain:"Maintain",

				Producer:"Maintain CommandWire",

				Source:"Element/Maintain/Configuration/Source/CommandWire/Derive.rs",

				Version:"command-wire/1",

				Schema:"Land.Certificate/1",

				Certificate:"Element/Mountain/Configuration/Generated/IPC/CommandWire.certificate.json",

				Inputs:&[
					"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",
					"Element/Common/Configuration/Source/Workbench/IPC/Channel/Priority/Priority.rs",
					"Element/Mountain/Configuration/Source/IPC/ReactorCommands/Command.rs",
					"Element/Mountain/Configuration/Source/IPC/ReactorCommands/Descriptor/Rows.rs",
					"Element/Mountain/Configuration/Source/IPC/ReactorDomainCommands/Command.rs",
					"Element/Mountain/Configuration/Source/IPC/ReactorDomainCommands/Descriptor/Rows.rs",
					"Substrate/Store/Source/Foundation/Vocabulary.rs",
				],

				Outputs:&[
					"Element/Mountain/Configuration/Generated/IPC/CommandWire.rs",
					"Element/Mountain/Configuration/Generated/IPC/CommandWire.certificate.json",
				],

				Regen:"cargo run -q -p Maintain -- CommandWire",

				Policy:"CheckedIn",

				Certificate_Policy:"Canonical",

				Gate:"CommandWireCheck",
			},
		},
		Derivation {
			ID:"Maintain.TestBuildContract",

			Version:"test-build-contract/1",

			Description:"Static upstream test-build contract (harness assets, test pins, applicability overlay, defaults) and its build-only provenance certificate",

			Verb:"Derivations",

			Section:Section::Artifacts,

			Artifact_Order:Some(21),

			Ledger:Ledger_Row {
				ID:"Maintain.TestBuildContract",

				Domain:"Maintain",

				Producer:"Maintain TestBuildContract",

				Source:"Element/Maintain/Configuration/Source/Derivation/TestBuild.rs",

				Version:"test-build-contract/1",

				Schema:"Land.Certificate/1",

				Certificate:"",

				Inputs:&[
					"Element/Rest/Configuration/Source/Test/Stage/Harness.rs",
					"Element/Rest/Configuration/Source/Test/Gate/Roots.rs",
					"Element/Maintain/Configuration/Source/Build/Driver/CLI/Environment/Test_Build.rs",
					"package.json",
					"Element/Rest/Test/Upstream/Applicability/land.json",
					"Element/Sky/Source/Workbench/TestHarness",
					"Element/Rest/Test/Upstream/Run.mjs",
					"Element/Rest/Test/Upstream/Build.ps1",
					"Element/Rest/Test/Upstream/ElectronOracle.mjs",
					"Element/Mountain/Test/Run.ps1",
					"Element/Mountain/Test/App/TauriIPCTransport.test.mjs",
					"Element/Rest/Configuration/Test/Program.json",
					"Element/Rest/Configuration/Source/Test/Build/Program.rs",
					"Element/Mountain/Configuration/Test/Program.json",
					"Element/Cocoon/Configuration/Test/Program.json",
				],

				Outputs:&[
					"Target/land-test/TestBuildContract.certificate.json",
				],

				Regen:"cargo run -q -p Maintain -- Derivations Emit --Only Maintain.TestBuildContract",

				Policy:"BuildOnly",

				Certificate_Policy:"GateOnly",

				Gate:"TestBuildContractCheck",
			},
		},
		Derivation {
			ID:"Maintain.DecisionPolicy",

			Version:"decision-policy/3",

			Description:"Generated decision policy: operation-class timeout/retry decisions with provenance",

			Verb:"DecisionPolicy",

			Section:Section::Artifacts,

			Artifact_Order:Some(22),

			Ledger:Ledger_Row {
				ID:"Maintain.DecisionPolicy",

				Domain:"Maintain",

				Producer:"Maintain DecisionPolicy",

				Source:"Element/Maintain/Configuration/Source/DecisionPolicy/Derive.rs",

				Version:"decision-policy/3",

				Schema:"Land.DecisionPolicy/1",

				Certificate:"",

				Inputs:&[
					"Element/Maintain/Configuration/Source/DecisionPolicy",
					"Substrate/Hosted/Source/Backoff/Policy.rs",
				],

				Outputs:&[
					"Element/Common/TypeScript/Generated/DecisionPolicy/DecisionPolicy.ts",
					"Element/Mountain/Configuration/Generated/DecisionPolicy/DecisionPolicy.rs",
					"Target/Knowledge.redb#DerivedDecisionPolicy",
				],

				Regen:"cargo run -q -p Maintain -- DecisionPolicy",

				Policy:"Mixed",

				Certificate_Policy:"GateOnly",

				Gate:"DecisionPolicyCheck",
			},
		},
		Derivation {
			ID:"Maintain.StateAuthority",

			Version:"state-authority/1",

			Description:"Generated single-authority state matrix: per-domain owner, upstream service fact, Sky projection/gate and mirror verdict",

			Verb:"StateAuthority",

			Section:Section::Artifacts,

			Artifact_Order:Some(23),

			Ledger:Ledger_Row {
				ID:"Maintain.StateAuthority",

				Domain:"Maintain",

				Producer:"Maintain StateAuthority",

				Source:"Element/Maintain/Configuration/Source/StateAuthority.rs",

				Version:"state-authority/1",

				Schema:"Land.StateAuthority/1",

				Certificate:"",

				Inputs:&[
					"Element/Maintain/Codegen/Source/Generator/Services/Record/Manifest.rs",
					"Target/Knowledge.redb#DerivedMainThreadProtocol",
					"Element/Sky/Source/Function/Sky/Bridge",
					"Element/Sky/Source/Function/Sky/Bridge/Function/InstallSkyBridge.ts",
					"Element/Wind/Source/IPC/SkyEvent.ts",
				],

				Outputs:&[
					"Element/Common/TypeScript/Generated/StateAuthority/StateAuthority.ts",
					"Target/Knowledge.redb#DerivedStateAuthority",
				],

				Regen:"cargo run -q -p Maintain -- StateAuthority",

				Policy:"Mixed",

				Certificate_Policy:"GateOnly",

				Gate:"StateAuthorityCheck",
			},
		},
		Derivation {
			ID:"Maintain.Ownership",

			Version:"ownership/1",

			Description:"Generated artifact ownership map: producer, owned outputs, declared consumers and drift findings",

			Verb:"Ownership",

			Section:Section::Artifacts,

			Artifact_Order:Some(24),

			Ledger:Ledger_Row {
				ID:"Maintain.Ownership",

				Domain:"Maintain",

				Producer:"Maintain Ownership",

				Source:"Element/Maintain/Configuration/Source/Ownership.rs",

				Version:"ownership/1",

				Schema:"Land.Ownership/1",

				Certificate:"",

				Inputs:&[
					"Element/Maintain/Configuration/Source/Registry.rs",
					"Element/Maintain/Configuration/Source/Registry",
					"Element/Maintain/Configuration/Source/Validate/Check/JSON_Boundary.rs",
					"Element/Maintain/Configuration/Source/Ownership.rs",
					"Element/*/Configuration/Generated",
					"Element/*/Source/Generated",
					".config/land/generated",
				],

				Outputs:&[".config/land/generated/ownership/Ownership.toml"],

				Regen:"cargo run -q -p Maintain -- Ownership",

				Policy:"CheckedIn",

				Certificate_Policy:"GateOnly",

				Gate:"ownership",
			},
		},
		Derivation {
			ID:"Maintain.WorkspaceTopology",

			Version:"workspace-topology/1",

			Description:"Typed workspace topology: npm packages, internal exports/dependencies, tsconfig paths, source aliases, Cargo members/dependencies/crate edges and ownership inputs",

			Verb:"WorkspaceTopology",

			Section:Section::Artifacts,

			Artifact_Order:Some(25),

			Ledger:Ledger_Row {
				ID:"Maintain.WorkspaceTopology",

				Domain:"Maintain",

				Producer:"Maintain WorkspaceTopology",

				Source:"Element/Maintain/Configuration/Source/Build/Resolution/WorkspaceTopology.rs",

				Version:"workspace-topology/1",

				Schema:"Land.WorkspaceTopology/1",

				Certificate:"",

				Inputs:&[
					"Element/Maintain/Configuration/Source/Build/Resolution/WorkspaceTopology",
					"package.json",
					"Element/Common/package.json",
					"Element/Wind/package.json",
					"Element/Sky/package.json",
					"Element/Cocoon/package.json",
					"Element/Rest/package.json",
					"Element/Worker/package.json",
					"Element/Echo/package.json",
					"Element/Common/tsconfig.base.json",
					"Element/Common/tsconfig.json",
					"Element/Sky/tsconfig.json",
					"Element/Wind/tsconfig.json",
					"Element/Cocoon/tsconfig.json",
					"Element/Echo/tsconfig.base.json",
					"Element/Worker/tsconfig.base.json",
					"Element/Cocoon/vitest.config.ts",
					"Element/Sky/vitest.config.ts",
					"Element/Wind/vitest.config.ts",
					"Element/Sky/astro.config.ts",
					"Cargo.toml",
					"Element/*/Cargo.toml",
					"Substrate/*/Cargo.toml",
				],

				Outputs:&[
					"Element/Maintain/Configuration/Generated/WorkspaceTopology/WorkspaceTopology.rs",
					"Element/Common/TypeScript/Generated/WorkspaceTopology/WorkspaceTopology.ts",
				],

				Regen:"cargo run -q -p Maintain -- WorkspaceTopology",

				Policy:"CheckedIn",

				Certificate_Policy:"GateOnly",

				Gate:"WorkspaceTopologyCheck",
			},
		},
	];

	ROWS
}

/// Declared artifact families that are not catalog derivations.
pub fn Other_Artifacts() -> &'static [Extra_Artifact] {
	static ROWS:&[Extra_Artifact] = &[
		Extra_Artifact {
			Order:3,

			Ledger:Ledger_Row {
				ID:"Maintain.Template",

				Domain:"Maintain",

				Producer:"Maintain Template",

				Source:"Element/Maintain/Configuration/Source/Template/Run/Fn.rs",

				Version:"1.0.0",

				Schema:"Land.Template/1",

				Certificate:"",

				Inputs:&[
					".config/land/profiles.toml",
					"Element/Maintain/Configuration/Source/Template",
				],

				Outputs:&[
					".config/land/generated/Profile_Descriptors.rs",
					".config/land/generated/pairings.toml",
					".config/land/generated/aliases.toml",
					".config/land/generated/profiles",
					".npmrc",
					".cargo/config.toml",
					"Element/README.md",
				],

				Regen:"cargo run -q -p Maintain -- Template",

				Policy:"CheckedIn",

				Certificate_Policy:"GateOnly",

				Gate:"TemplateCheck",
			},
		},
		Extra_Artifact {
			Order:8,

			Ledger:Ledger_Row {
				ID:"Rest.Fact.TauriConfig",

				Domain:"Rest",

				Producer:"Rest::Fact::Upstream::TauriConfig",

				Source:"Element/Rest/Configuration/Source/Fact/Upstream/TauriConfig.rs",

				Version:"1.0.0",

				Schema:"Rest.Fact.TauriConfig/1",

				Certificate:"",

				Inputs:&["Element/Mountain/tauri.conf.json"],

				Outputs:&["Target/Knowledge.redb#Upstream.TauriConfig"],

				Regen:"cargo run -q -p Maintain -- Facts",

				Policy:"BuildOnly",

				Certificate_Policy:"GateOnly",

				Gate:"derivations",
			},
		},
		Extra_Artifact {
			Order:26,

			Ledger:Ledger_Row {
				ID:"Common.Build.Projections",

				Domain:"Common",

				Producer:"Common Build",

				Source:"Element/Common/Configuration/Build.rs",

				Version:"1",

				Schema:"Land.Common.Build/1",

				Certificate:"",

				Inputs:&[
					"Substrate/Hosted/Source/ErrorTaxonomy.rs",
					"Element/Common/Configuration/Source/Communication/Telemetry/Schema.rs",
					"Element/Common/Configuration/Source/Provider/Registration.rs",
					"Element/Common/Configuration/Source/Communication/Transport/Policy.rs",
					"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",
				],

				Outputs:&[
					"Element/Common/Configuration/Source/Generated/ErrorTaxonomy.rs",
					"Element/Common/Configuration/Source/Generated/TelemetrySchema.rs",
					"Element/Common/Configuration/Source/Generated/ProviderRegistration.rs",
					"Element/Common/Configuration/Source/Generated/TransportPolicy.rs",
					"Element/Common/TypeScript/Generated/TelemetrySchema.ts",
					"Element/Common/TypeScript/Generated/TelemetrySchema/Constants.ts",
					"Element/Common/TypeScript/Generated/ProviderRegistration/ProviderRegistration.ts",
					"Element/Common/TypeScript/Generated/TransportPolicy.ts",
					"Element/Common/TypeScript/Generated/TransportPolicy/Constants.ts",
					"Element/Common/TypeScript/Generated/TransportPolicy/Policy.ts",
					"Element/Common/TypeScript/Function/ErrorTaxonomy.ts",
				],

				Regen:"cargo build -p Common",

				Policy:"CheckedIn",

				Certificate_Policy:"GateOnly",

				Gate:"ownership",
			},
		},
		Extra_Artifact {
			Order:29,

			Ledger:Ledger_Row {
				ID:"Mountain.ReactorConformance",

				Domain:"Mountain",

				Producer:"Mountain ReactorConformance",

				Source:"Element/Mountain/Configuration/Source/IPC/ReactorConformance/Report/Export.rs",

				Version:"2",

				Schema:"Land.Derived.ReactorConformanceCertificate/1",

				Certificate:"",

				Inputs:&[
					"Element/Mountain/Configuration/Source/IPC/ReactorConformance.rs",
					"Element/Mountain/Configuration/Source/IPC/ReactorConformance/Report.rs",
					"Element/Mountain/Configuration/Source/IPC/ReactorConformance/Report/Export.rs",
				],

				Outputs:&[
					"Target/Knowledge.redb#DerivedReactorConformanceCertificate",
				],

				Regen:"LAND_CONFORMANCE_WRITE=1 cargo test -p Mountain --offline --lib --features ReactorBackend ReactorConformance -- IPC::ReactorConformance",

				Policy:"BuildOnly",

				Certificate_Policy:"GateOnly",

				Gate:"ownership",
			},
		},
		Extra_Artifact {
			Order:33,

			Ledger:Ledger_Row {
				ID:"Rest.Fact.Upstream.Contribution",

				Domain:"Rest",

				Producer:"Rest Fact",

				Source:"Element/Rest/Configuration/Source/Fact/Upstream/Contribution/Projection.rs",

				Version:"1",

				Schema:"Land.Rest.Fact.Contribution/1",

				Certificate:"",

				Inputs:&[
					"Target/Knowledge.redb#Upstream.Contribution",
					"Element/Rest/Configuration/Source/Fact/Upstream/Contribution.rs",
				],

				Outputs:&[
					"Element/Rest/Configuration/Generated/ConfigurationModel.rs",
					"Element/Rest/Configuration/Generated/ContributionRegistry.rs",
					"Element/Sky/Source/Generated/ContributionRegistry.ts",
					"Target/Knowledge.redb#DerivedContributionRegistry",
					"Target/Knowledge.redb#DerivedConfigurationModel",
				],

				Regen:"cargo run -q -p Maintain -- Facts",

				Policy:"Mixed",

				Certificate_Policy:"GateOnly",

				Gate:"facts",
			},
		},
		Extra_Artifact {
			Order:34,

			Ledger:Ledger_Row {
				ID:"Water.Emit",

				Domain:"Water",

				Producer:"Water",

				Source:"Element/Water/Emit/Source/Stage/Emit/Write_Manifest.rs",

				Version:"1",

				Schema:"Land.Derived.WaterEmitState/1",

				Certificate:"",

				Inputs:&[
					"Element/Water/Emit/Source/Stage/Emit/Write_Manifest.rs",
					"Element/Water/Emit/Source/Protocol/Cocoon/Write_Cocoon.rs",
					"Element/Water/Emit/Source/Protocol/Vine/Write_Vine.rs",
					"Element/Water/Emit/Source/Surface/SurfaceTree/Write_Element.rs",
				],

				Outputs:&[
					"Target/Knowledge.redb#DerivedWaterEmitState",
				],

				Regen:"cargo run -p Maintain -- Build --Profile debug-mountain",

				Policy:"BuildOnly",

				Certificate_Policy:"GateOnly",

				Gate:"WaterEmitCheck",
			},
		},
		Extra_Artifact {
			Order:35,

			Ledger:Ledger_Row {
				ID:"Water.Surface",

				Domain:"Water",

				Producer:"Water",

				Source:"Element/Water/Surface/Source/Surface.rs",

				Version:"1",

				Schema:"Land.Water.Surface/1",

				Certificate:"",

				Inputs:&[
					"Element/Water/Surface/Source/Surface.rs",
					"Element/Water/SurfaceTable.rs",
				],

				Outputs:&[
					"Element/Water/Generated/Water/ILanguageFeaturesService.rs",
				],

				Regen:"cargo run -q -p Water -- Surface",

				Policy:"CheckedIn",

				Certificate_Policy:"GateOnly",

				Gate:"ownership",
			},
		},
		Extra_Artifact {
			Order:38,

			Ledger:Ledger_Row {
				ID:"Mountain.Consumer.RestConfigurationModel",

				Domain:"Mountain",

				Producer:"Mountain Consumer RestConfigurationModel",

				Source:"Element/Mountain/Configuration/Source/Library.rs",

				Version:"1",

				Schema:"Land.Mountain.Consumer/1",

				Certificate:"",

				Inputs:&[
					"Element/Rest/Configuration/Generated/ConfigurationModel.rs",
					"Element/Mountain/Configuration/Generated/Water/Surfaces.rs",
				"Element/Mountain/Configuration/Generated/Transport/Manifest.rs",
				"Element/Mountain/Configuration/Generated/Transport/DispatchGraph.rs",
				"Element/Mountain/Configuration/Generated/FeatureCore/Manifest.rs",
					"Element/Mountain/Configuration/Generated/Fact/Keys.rs",
					"Element/Mountain/Configuration/Generated/Fact/VSCodeAPI.rs",
					"Element/Mountain/Configuration/Generated/Fact/VSCodeDts.rs",
					"Element/Mountain/Configuration/Generated/Fact/LanguageAssociations.rs",
					"Element/Mountain/Configuration/Generated/Asset/Tables.rs",
					"Element/Mountain/Configuration/Generated/IPC/CommandWire.rs",
				],

				Outputs:&[],

				Regen:"cargo build -p Mountain",

				Policy:"DirectiveOnly",

				Certificate_Policy:"DirectiveOnly",

				Gate:"ownership",
			},
		},
		Extra_Artifact {
			Order:39,

			Ledger:Ledger_Row {
				ID:"Mountain.Consumer.RestContributionRegistry",

				Domain:"Mountain",

				Producer:"Mountain Consumer RestContributionRegistry",

				Source:"Element/Mountain/Configuration/Source/Command/Registry.rs",

				Version:"1",

				Schema:"Land.Mountain.Consumer/1",

				Certificate:"",

				Inputs:&[
					"Element/Rest/Configuration/Generated/ContributionRegistry.rs",
					"Element/Mountain/Configuration/Generated/Rest/Commands.rs",
				],

				Outputs:&[],

				Regen:"cargo build -p Mountain",

				Policy:"DirectiveOnly",

				Certificate_Policy:"DirectiveOnly",

				Gate:"ownership",
			},
		},
		Extra_Artifact {
			Order:40,

			Ledger:Ledger_Row {
				ID:"Mountain.Consumer.RestVSCodeFacts",

				Domain:"Mountain",

				Producer:"Mountain Consumer RestVSCodeFacts",

				Source:"Element/Mountain/Configuration/Source/Environment/Language/ReactorProviders/Providers/Catalog.rs",

				Version:"1",

				Schema:"Land.Mountain.Consumer/1",

				Certificate:"",

				Inputs:&[
					"Element/Mountain/Configuration/Generated/Fact/VSCodeAPI.rs",
					"Element/Mountain/Configuration/Generated/Fact/VSCodeDts.rs",
				],

				Outputs:&[],

				Regen:"cargo build -p Mountain",

				Policy:"DirectiveOnly",

				Certificate_Policy:"DirectiveOnly",

				Gate:"ownership",
			},
		},
		Extra_Artifact {
			Order:41,

			Ledger:Ledger_Row {
				ID:"Rest.Fact.Upstream.VSCodeSchema",

				Domain:"Rest",

				Producer:"Rest Inspect Fact",

				Source:"Element/Rest/Configuration/Source/Fact/Upstream/VSCodeSchema/Write.rs",

				Version:"1",

				Schema:"Land.Rest.Fact.VSCodeSchema/1",

				Certificate:"",

				Inputs:&[
					"Element/Rest/Configuration/Source/Fact/Upstream/VSCodeSchema/Write.rs",
					"Target/Knowledge.redb#Upstream.VSCodeAPI",
					"Target/Knowledge.redb#Upstream.VSCodeDTS",
					"Target/Knowledge.redb#Upstream.VSCodeDTSSurface",
				],

				Outputs:&[
					"Element/Mountain/Configuration/Generated/Fact/VSCodeAPI.rs",
					"Element/Mountain/Configuration/Generated/Fact/VSCodeDts.rs",
				],

				Regen:"cargo run -q -p Maintain -- Facts",

				Policy:"CheckedIn",

				Certificate_Policy:"GateOnly",

				Gate:"facts",
			},
		},
		Extra_Artifact {
			Order:42,

			Ledger:Ledger_Row {
				ID:"Maintain.Registry",

				Domain:"Maintain",

				Producer:"Maintain Registry",

				Source:"Element/Maintain/Configuration/Source/Registry/Projection.rs",

				Version:"1",

				Schema:"Land.Derived.GenerationRegistry/1",

				Certificate:"",

				Inputs:&[
					"Element/Maintain/Configuration/Source/Registry.rs",
					"Element/Maintain/Configuration/Source/Registry",
					"Element/Maintain/Configuration/Source/Registry/Projection.rs",
				],

				Outputs:&[
					"Target/Knowledge.redb#DerivedGenerationRegistry",
				],

				Regen:"cargo run -q -p Maintain -- Build --Profile debug-mountain",

				Policy:"BuildOnly",

				Certificate_Policy:"GateOnly",

				Gate:"derivations",
			},
		},
	];

	ROWS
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

			Ledger_ID:"Maintain.Codegen.Product",

			Enum_Order:1,

			Run:Run_Product,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::Identity,

			Name:"Identity",

			Description:"Emit the typed identity and fan the product document out.",

			Operation_Order:Some(2),

			Non_Operation:"",

			Ledger_ID:"Maintain.Codegen.Identity",

			Enum_Order:2,

			Run:Run_Identity,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::Endpoint,

			Name:"Endpoint",

			Description:"Emit the Rust and TypeScript fixed-endpoint constants from the Common endpoint table.",

			Operation_Order:Some(3),

			Non_Operation:"",

			Ledger_ID:"Maintain.Codegen.Endpoint",

			Enum_Order:3,

			Run:Run_Endpoint,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::Sync,

			Name:"Sync",

			Description:"Emit the handler registry and the IPC channel, route, define and stub mirrors.",

			Operation_Order:Some(4),

			Non_Operation:"",

			Ledger_ID:"Maintain.Codegen.Sync",

			Enum_Order:4,

			Run:Run_Sync,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::Contract,

			Name:"Contract",

			Description:"Extract one upstream operation and write its Plan.",

			Operation_Order:Some(5),

			Non_Operation:"",

			Ledger_ID:"Maintain.Codegen.Contract",

			Enum_Order:5,

			Run:Run_Contract,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::Reconcile,

			Name:"Reconcile",

			Description:"Compare the Plan against the Export that claims it.",

			Operation_Order:None,

			Non_Operation:"compares a Plan with an Export and emits nothing",

			Ledger_ID:"",

			Enum_Order:6,

			Run:Run_Reconcile,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::Tier,

			Name:"Tier",

			Description:"Emit the Wind tier mirror from the capability table.",

			Operation_Order:Some(6),

			Non_Operation:"",

			Ledger_ID:"Maintain.Codegen.Tier",

			Enum_Order:7,

			Run:Run_Tier,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::DirectoryFence,

			Name:"DirectoryFence",

			Description:"Emit the four per-owner directory fences from `Runtime::Walk::Skip`.",

			Operation_Order:Some(7),

			Non_Operation:"",

			Ledger_ID:"Maintain.Codegen.DirectoryFence",

			Enum_Order:8,

			Run:Run_DirectoryFence,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::Reverse,

			Name:"Reverse",

			Description:"Emit the Cocoon reverse route manifest, typed adapters and ExtHost protocol projection from the committed policy/facts.",

			Operation_Order:Some(8),

			Non_Operation:"",

			Ledger_ID:"Maintain.Codegen.Reverse",

			Enum_Order:9,

			Run:Run_Reverse,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::Services,

			Name:"Services",

			Description:"Emit the Sky bridge service-bag declarations from the authored manifest and the Rest fact rows.",

			Operation_Order:Some(11),

			Non_Operation:"",

			Ledger_ID:"Maintain.Codegen.Services",

			Enum_Order:10,

			Run:Run_Services,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::Transport,

			Name:"Transport",

			Description:"Emit the Rust transport manifest table and the Rust and TypeScript dispatch graphs from the Rest facts, Common IPC/SkyEvent registries, Water/Vine tables and Maintain reverse, handler and effect-claim tables.",

			Operation_Order:Some(12),

			Non_Operation:"",

			Ledger_ID:"Maintain.Codegen.Transport",

			Enum_Order:11,

			Run:Run_Transport,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::DTO,

			Name:"DTO",

			Description:"Emit the Sky DTO declarations and Mountain DTO aliases from the Common DTO family manifest and the Mountain DTO classification.",

			Operation_Order:Some(13),

			Non_Operation:"",

			Ledger_ID:"Maintain.Codegen.DTO",

			Enum_Order:12,

			Run:Run_DTO,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::Profiles,

			Name:"Profiles",

			Description:"Emit the per-route Cargo profile configs, pairings and aliases.",

			Operation_Order:None,

			Non_Operation:"emitted by Template::Profiles::Project and gated by TemplateCheck",

			Ledger_ID:"",

			Enum_Order:13,

			Run:Run_Profiles,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::MainThreadProtocol,

			Name:"MainThreadProtocol",

			Description:"Emit the Cocoon MainThread wire, ownership and parameter-shape table from Rest protocol facts and the authored policy.",

			Operation_Order:Some(9),

			Non_Operation:"",

			Ledger_ID:"Maintain.Codegen.MainThreadProtocol",

			Enum_Order:14,

			Run:Run_MainThreadProtocol,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::SkyBridgeAdapters,

			Name:"SkyBridgeAdapters",

			Description:"Emit the typed Sky bridge adapter module (registration tables, DTO decoders, handle map and owner guards) from Rest protocol facts, the generated MainThreadProtocol rows and the authored bridge policy.",

			Operation_Order:Some(10),

			Non_Operation:"",

			Ledger_ID:"Maintain.Codegen.SkyBridgeAdapters",

			Enum_Order:15,

			Run:Run_SkyBridgeAdapters,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::DiagnosticRegistry,

			Name:"DiagnosticRegistry",

			Description:"Emit the generated TypeScript diagnostic code registry from the Hosted authored rows.",

			Operation_Order:Some(14),

			Non_Operation:"",

			Ledger_ID:"Maintain.Codegen.DiagnosticRegistry",

			Enum_Order:16,

			Run:Run_DiagnosticRegistry,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::EnvironmentRegistry,

			Name:"EnvironmentRegistry",

			Description:"Emit the typed Rust and TypeScript environment accessors from the Hosted environment-variable registry.",

			Operation_Order:Some(15),

			Non_Operation:"",

			Ledger_ID:"Maintain.Codegen.EnvironmentRegistry",

			Enum_Order:17,

			Run:Run_EnvironmentRegistry,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::URISchemeRegistry,

			Name:"URISchemeRegistry",

			Description:"Emit the Rust and TypeScript URI-scheme registry projections from the Common URI-scheme table.",

			Operation_Order:Some(16),

			Non_Operation:"",

			Ledger_ID:"Maintain.Codegen.URISchemeRegistry",

			Enum_Order:18,

			Run:Run_URISchemeRegistry,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::TerminalRegistry,

			Name:"TerminalRegistry",

			Description:"Emit the Rust and TypeScript terminal registry projections from the Common terminal table.",

			Operation_Order:Some(17),

			Non_Operation:"",

			Ledger_ID:"Maintain.Codegen.TerminalRegistry",

			Enum_Order:19,

			Run:Run_TerminalRegistry,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::ValueConverters,

			Name:"ValueConverters",

			Description:"Emit the Rust wire converters and TypeScript upstream converters from the Common value-type conversion table.",

			Operation_Order:Some(18),

			Non_Operation:"",

			Ledger_ID:"Maintain.Codegen.ValueConverters",

			Enum_Order:20,

			Run:Run_ValueConverters,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::ObjectOwnership,

			Name:"ObjectOwnership",

			Description:"Emit the Rust and TypeScript per-object ownership projections from the Common object-ownership table.",

			Operation_Order:Some(19),

			Non_Operation:"",

			Ledger_ID:"Maintain.Codegen.ObjectOwnership",

			Enum_Order:21,

			Run:Run_ObjectOwnership,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::PathLayout,

			Name:"PathLayout",

			Description:"Emit the TypeScript path-layout projection from the Common path-layout table.",

			Operation_Order:Some(20),

			Non_Operation:"",

			Ledger_ID:"Maintain.Codegen.PathLayout",

			Enum_Order:22,

			Run:Run_PathLayout,
		},
		Codegen_Verb {
			Enum:crate::Codegen::Engine::Verb::Enum::EnvironmentDescriptor,

			Name:"EnvironmentDescriptor",

			Description:"Emit the TypeScript environment-descriptor projection from the Mountain descriptor schema and the Common path layout.",

			Operation_Order:Some(21),

			Non_Operation:"",

			Ledger_ID:"Maintain.Codegen.EnvironmentDescriptor",

			Enum_Order:23,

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
				Declare_File("Element/Maintain/Configuration/Source/Gate/Derivation.rs"),
				Declare_File("Element/Maintain/Configuration/Source/FeatureMatrix"),
				Declare_File("Element/Maintain/Configuration/Source/FeatureMatrix.rs"),
				Declare_File("Element/Maintain/FeatureCore/Source"),
				Declare_File("Element/Maintain/Configuration/Source/Build/Resolution/Profile_Descriptor"),
				Declare_File("Element/Common/Configuration/Source/Domain/Profile"),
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
				Declare_File("Element/Maintain/Configuration/Source/Gate/Derivation.rs"),
				Declare_File("Element/Maintain/Configuration/Source/FeatureCore"),
				Declare_File("Element/Maintain/FeatureCore/Source"),
				Declare_File("Element/Maintain/Configuration/Source/FeatureCore.rs"),
				Declare_File("Element/Common/Configuration/Source/Domain/Profile"),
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
				Declare_File("Element/Maintain/Configuration/Source/Gate/Derivation.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Derivation/Conformance.rs"),
				Declare_File("Element/Mountain/Configuration/Source/IPC/ReactorConformance"),
				Declare_File("Substrate/Reactor/Source/Conformance"),
				Declare_Digest("Target/Knowledge.redb#DerivedReactorConformanceCertificate"),
			],

			Run:crate::Gate::Derivation::Conformance_Gate,
		},
		Gate {
			Name:"FeatureConformanceGate",

			Description:"Feature x strategy x flavor conformance matrix invariants and freshness",

			Needs_Root:true,

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Gate/Derivation.rs"),
				Declare_File("Element/Maintain/Configuration/Source/FeatureConformance"),
				Declare_File("Element/Maintain/Configuration/Source/FeatureConformance.rs"),
				Declare_File("Element/Maintain/FeatureCore/Source"),
			],

			Run:crate::Gate::Derivation::Feature_Conformance_Gate,
		},
		Gate {
			Name:"ReactorDescriptorsCheck",

			Description:"ReactorCommands/ReactorDomainCommands descriptor metadata derivation reports no Problems",

			Needs_Root:true,

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Gate/Derivation.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Derivation/ReactorDescriptors.rs"),
			],

			Run:crate::Gate::Derivation::Reactor_Descriptors_Check,
		},
		Gate {
			Name:"TestBuildContractCheck",

			Description:"Static upstream test-build contract derivation reports no Problems",

			Needs_Root:true,

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Gate/Derivation.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Derivation/TestBuild.rs"),
			],

			Run:crate::Gate::Derivation::Test_Build_Contract_Check,
		},
		Gate {
			Name:"LanguageAssociationsGate",

			Description:"Language-association tables and canonical certificate are fresh and valid",

			Needs_Root:true,

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Gate/Derivation.rs"),
				Declare_File("Element/Maintain/Configuration/Source/LanguageAssociations"),
				Declare_File("Element/Maintain/Configuration/Source/LanguageAssociations.rs"),
			],

			Run:crate::LanguageAssociations::Gate::Check,
		},
		Gate {
			Name:"AssetTablesGate",

			Description:"Static asset MIME rows and localized theme tables are fresh and valid",

			Needs_Root:true,

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Gate/Derivation.rs"),
				Declare_File("Element/Maintain/Configuration/Source/AssetTables"),
				Declare_File("Element/Maintain/Configuration/Source/AssetTables.rs"),
			],

			Run:crate::AssetTables::Gate::Check,
		},
		Gate {
			Name:"CommandWireCheck",

			Description:"Typed command-wire module and certificate are fresh and valid",

			Needs_Root:true,

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Gate/Derivation.rs"),
				Declare_File("Element/Maintain/Configuration/Source/CommandWire"),
				Declare_File("Element/Maintain/Configuration/Source/CommandWire.rs"),
			],

			Run:crate::CommandWire::Gate::Check,
		},
		Gate {
			Name:"DecisionPolicyCheck",

			Description:"Decision policy derivation and projections are fresh and valid",

			Needs_Root:true,

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Gate/Derivation.rs"),
				Declare_File("Element/Maintain/Configuration/Source/DecisionPolicy"),
				Declare_File("Element/Maintain/Configuration/Source/DecisionPolicy.rs"),
				Declare_Digest("Target/Knowledge.redb#DerivedDecisionPolicy"),
			],

			Run:crate::DecisionPolicy::Gate::Check,
		},
		Gate {
			Name:"StateAuthorityCheck",

			Description:"Single-authority state matrix projection is fresh",

			Needs_Root:true,

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Gate/Derivation.rs"),
				Declare_File("Element/Maintain/Configuration/Source/StateAuthority.rs"),
				Declare_Digest("Target/Knowledge.redb#DerivedStateAuthority"),
			],

			Run:crate::StateAuthority::Check,
		},
		Gate {
			Name:"BuildIntegralityCheck",

			Description:"The normal build graph reaches every registered producer, domain, gate and validator",

			Needs_Root:true,

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Gate/Derivation.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Build/Driver/Integrality.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Registry.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Registry"),
			],

			Run:crate::Build::Driver::Integrality::Fn,
		},
		Gate {
			Name:"OwnershipMapCheck",

			Description:"Ownership::Check::Fn: every generated artifact has an owner/producer and declared consumers; no internal JSON remains; generated/bundle/package/database/cache sizes stay within relative ratchets or explicit allowances",

			Needs_Root:true,

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Gate/Derivation.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Ownership"),
				Declare_File("Element/Maintain/Configuration/Source/Ownership.rs"),
				Declare_File("Element/Maintain/Configuration/Ownership/SizeBaseline.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Registry.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Registry"),
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Bundle_DCE.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Silent_Failure.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Build/Driver/CLI/Size"),
				Declare_File("Element/Maintain/Configuration/Source/Build/Resolution/WorkspaceTopology"),
				Declare_File("Substrate/Hosted/Source/Cache/Shared.rs"),
				Declare_File("Substrate/Hosted/Source/Stage/Budget.rs"),
				Declare_Owner("Maintain"),
				Declare_Owner("Water"),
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
				Declare_File("Element/Maintain/Configuration/Source/Gate/Derivation.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Build/Order.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Build/Order"),
				Declare_File("Element/Maintain/Configuration/Source/Registry.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Registry"),
			],

			Run:crate::Build::Order::Fn,
		},
		Gate {
			Name:"WorkspaceTopologyCheck",

			Description:"WorkspaceTopology::Check::Fn: package exports/dependencies, tsconfig paths, source aliases, Cargo members/workspace dependencies and ownership inputs match the topology projection",

			Needs_Root:true,

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Gate/Derivation.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Build/Resolution/WorkspaceTopology"),
				Declare_File("Cargo.toml"),
				Declare_File("Element/Common/package.json"),
				Declare_File("Element/Wind/package.json"),
				Declare_File("Element/Sky/package.json"),
				Declare_File("Element/Cocoon/package.json"),
				Declare_File("Element/Rest/package.json"),
				Declare_File("Element/Worker/package.json"),
				Declare_File("Element/Echo/package.json"),
			],

			Run:crate::Build::Resolution::WorkspaceTopology::Check::Fn,
		},
		Gate {
			Name:"ValidationHarnessCheck",

			Description:"The whole Validate registry runs through Validate::Run_Gated and reports no Error rows",

			Needs_Root:true,

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Gate/Derivation.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Validate"),
				Declare_File("Element/Maintain/Configuration/Source/Validate.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Registry.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Registry"),
			],

			Run:crate::Gate::Derivation::Validation_Harness_Check,
		},
		Gate {
			Name:"PerformanceBudgetCheck",

			Description:"Portable relative performance budgets: catalog invariants hold and recorded traces show no meaningful regression",

			Needs_Root:true,

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Performance.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Performance"),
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
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Defines.rs"),
				Declare_File("Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs"),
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
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Tauri_Config.rs"),
				Declare_File("Element/Mountain/tauri.conf.json"),
				Declare_File("Element/Mountain/tauri.conf.prod.json"),
				Declare_File("Element/Mountain/tauri.microsoftstore.conf.json"),
				Declare_File("Element/Mountain/Cargo.toml"),
				Declare_File("Element/Mountain/Configuration/TauriSecurity.json"),
			],

			Run:crate::Validate::Check::Tauri_Config::Run,
		},
		Validator {
			Name:"dto-contracts",

			Description:"DTO wire-name, alias, optionality and certificate contract checks",

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/DTO_Contracts.rs"),
				Declare_File("Element/Sky/Source/Generated/DTO"),
				Declare_File("Element/Common/TypeScript/Generated/Contract"),
				Declare_File("Element/Common/Configuration/Source/Generated/Contract"),
				Declare_File("Element/Maintain/Derive/Source/DTO"),
				Declare_File("Element/Maintain/Codegen/Source/Generator/DTO"),
				Declare_File("Element/Maintain/Codegen/Source/Derivation/DTO.rs"),
				Declare_File("Element/Maintain/Codegen/Source/Contract"),
				Declare_File("Element/Common/Configuration/Source/Contract"),
				Declare_File("Element/Mountain/Configuration/Source"),
			],

			Run:crate::Validate::Check::DTO_Contracts::Run,
		},
		Validator {
			Name:"runtime-ts",

			Description:"Generated runtime TypeScript parses and matches its owners",

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Runtime_Ts.rs"),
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
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Fact_Derived_Keys.rs"),
				Declare_File("Element/Mountain/Configuration/Generated/Fact/Keys.rs"),
				Declare_File("Element/Mountain/Configuration/Generated/Fact/Keys.certificate.json"),
				Declare_File("Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/LanguageFeatures/Routing/Channels.rs"),
				Declare_Digest("Target/Knowledge.redb#Upstream.VSCodeProtocol"),
				Declare_Digest("Target/Knowledge.redb#Contract.Channel"),
			],

			Run:crate::Validate::Check::Fact_Derived_Keys::Run,
		},
		Validator {
			Name:"facts",

			Description:"Rest fact snapshot exists and is fresh",

						Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Facts.rs"),
				Declare_File("Element/Rest/Configuration/Generated"),
				Declare_File("Element/Mountain/Configuration/Generated/Rest/Commands.rs"),
				Declare_File("Element/Sky/Source/Generated"),
				Declare_File("Element/Rest/Configuration/Source/CLI/Run/Inspect/Fact"),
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
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Knowledge_DCE_Parity.rs"),
				Declare_File("Element/Wind/Source/Service/TauriMainProcessService/Tier/Generated/RouteDispatch.ts"),
				Declare_File("Element/Maintain/Configuration/Source/KnowledgeDCE"),
				Declare_Digest("Target/Knowledge.redb#DerivedKnowledgeDCEPlan"),
				Declare_Digest("Target/Knowledge.redb#DerivedKnowledgeDCEState"),
			],

			Run:crate::Validate::Check::Knowledge_DCE_Parity::Run,
		},
		Validator {
			Name:"shared-framework",

			Description:"Shared-framework hard rules and ratchet baselines",

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Shared_Framework.rs"),
				Declare_File("Element/Maintain/Configuration/Validate/Baseline/shared-framework.json"),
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
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Bundle_DCE.rs"),
				Declare_File("Element/Sky/Target/Static"),
				Declare_File("Element/Rest/Target/Static"),
			],

			Run:crate::Validate::Check::Bundle_DCE::Run,
		},
		Validator {
			Name:"derivations",

			Description:"Derivation catalog metadata, certificates and profile/feature matrix",

						Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Derivations.rs"),
				Declare_File("Element/Maintain/Configuration/Validate/Derivations.json"),
				Declare_File("Element/Maintain/Configuration/Source/Derivation"),
				Declare_File("Element/Maintain/Configuration/Source/Registry.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Registry"),
				Declare_File("Element/Maintain/Configuration/Source/Codegen"),
				Declare_File("Element/Maintain/Codegen/Source"),
				Declare_File("Element/Maintain/FeatureCore/Source"),
				Declare_File("Element/Maintain/Knowledge/Source"),
				Declare_File("Element/Rest/Generated/Fact"),
				Declare_File("Element/Rest/Configuration/Source/CLI/Run/Inspect/Fact/FactTable/Tree.rs"),
				Declare_File("Element/Mountain/Cargo.toml"),
				Declare_File(".config/land/generated/Profile_Descriptors.rs"),
				Declare_File(".config/land/generated/pairings.toml"),
				Declare_Digest("Target/Knowledge.redb#DerivedGenerationRegistry"),
			],

			Run:crate::Validate::Check::Derivations::Run,
		},
		Validator {
			Name:"provenance",

			Description:"Generated-artifact provenance manifest digests are fresh",

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Provenance.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Provenance"),
				Declare_File("Element/Maintain/Configuration/Source/Registry.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Registry"),
				Declare_Owner("Maintain"),
				Declare_Owner("Water"),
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
				Declare_File("Element/Maintain/Configuration/Source/Tools/TauriSurface.rs"),
				Declare_File("Element/Mountain/tauri.conf.json"),
				Declare_File("Element/Mountain/permissions"),
				Declare_File("Element/Mountain/capabilities"),
				Declare_File("Element/Mountain/Configuration/TauriSecurity.json"),
				Declare_File("Element/Mountain/Cargo.toml"),
				Declare_File("Element/Mountain/Configuration/Generated/Tauri"),
				Declare_File(".config/land/profiles.toml"),
				Declare_File("Element/Maintain/Codegen/Source/Output/Tier/CargoFeatures.rs"),
				Declare_File("Element/Maintain/Codegen/Source/Output/Tier/Table/Capabilities.rs"),
				Declare_File("Substrate/Hosted/Source/MIME/FromExtension.rs"),
				Declare_Digest("Target/Knowledge.redb#Upstream.TauriConfig"),
			],

			Run:crate::Validate::Registry::Tool_Tauri_Surface,
		},
		Validator {
			Name:"tauri-scripts",

			Description:"Embedded Tauri runtime scripts parse and carry no unresolved placeholders",

						Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Tools/TauriScripts.rs"),
				Declare_File("Dependency/Tauri/Dependency/Tauri"),
			],

			Run:crate::Validate::Registry::Tool_Tauri_Scripts,
		},
		Validator {
			Name:"tauri-global-api",

			Description:"Tauri global API stays lazy",

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Tools/TauriGlobalAPI.rs"),
				Declare_File("Element/Sky/Source"),
				Declare_File("Element/Wind/Source"),
				Declare_File("Element/Rest/Configuration/Source"),
				Declare_File("Element/Cocoon/Source"),
				Declare_File("Element/Common/Source"),
				Declare_File("Element/Worker/Source"),
				Declare_File("Element/Mountain/Configuration/Source"),
				Declare_File("Element/Maintain/Configuration/Source"),
				Declare_File("Substrate/Store/Source/Interface/Host/Declaration/Template/Defaults_Decl.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/TauriConfigOverride.rs"),
				Declare_File("Element/Mountain/Configuration/Source/Binary/Build/Builder/WindowBuild/TauriDiag.ts"),
				Declare_File("Dependency/Tauri/Dependency/Tauri"),
			],

			Run:crate::Validate::Registry::Tool_Tauri_Global_API,
		},
		Validator {
			Name:"tauri-patch-boundary",

			Description:"Vendored Tauri/Tao/Wry patch registry and helper wiring",

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Tools/TauriPatchBoundary.rs"),
				Declare_File("Element/Maintain/Configuration/Data/TauriPatchBoundary.json"),
				Declare_File("Dependency/Tauri/Dependency/Tauri/crates"),
				Declare_File("Dependency/Tauri/Dependency/Wry/src"),
				Declare_File("Dependency/Tauri/Dependency/PluginsWorkspace/plugins"),
				Declare_File("Element/Mountain"),
			],

			Run:crate::Validate::Registry::Tool_Tauri_Patch_Boundary,
		},
		Validator {
			Name:"build-config",

			Description:"Cargo/Tauri build configuration invariants",

						Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Tools/BuildConfig.rs"),
				Declare_File(".cargo/config.toml"),
				Declare_File("Cargo.toml"),
				Declare_File("Element/Mountain/Cargo.toml"),
				Declare_File("Element/Mountain/tauri.conf.json"),
				Declare_File("Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/TauriConfigOverride.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/Execute.rs"),
			],

			Run:crate::Validate::Registry::Tool_Build_Config,
		},
		Validator {
			Name:"nls",

			Description:"NLS localization artifacts and typed projections are current",

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Tools/NLS.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Tools/NLS"),
				Declare_File("Element/Rest/Target/Bundle"),
				Declare_File("Dependency/Microsoft/Dependency/Editor/build/lib/i18n.ts"),
				Declare_File("Dependency/Microsoft/Dependency/Editor/extensions/*/package.nls*.json"),
				Declare_File("Element/Common/Configuration/Source/Workbench/Localization/LocaleLabels.rs"),
				Declare_File("Element/Common/Configuration/Source/Generated/NLS"),
				Declare_File("Element/Sky/Source/Generated/NLS"),
			],

			Run:crate::Validate::Registry::Tool_NLS,
		},
		Validator {
			Name:"coverage-matrix",

			Description:"Derived coverage summary tables",

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Tools/CoverageMatrix.rs"),
				Declare_File("Documentation/GitHub/VSCode-API-Coverage-Matrix.md"),
				Declare_Digest("Target/Knowledge.redb#Upstream.VSCodeAPI"),
			],

			Run:crate::Validate::Registry::Tool_Coverage_Matrix,
		},
		Validator {
			Name:"service-graph",

			Description:"Static workbench DI, service bag and Tauri state graph",

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/ServiceGraph"),
				Declare_File("Element/Sky/Source/Function/Sky/Bridge/Services.d.ts"),
				Declare_File("Element/Sky/Source"),
				Declare_File("Element/Wind/Source"),
				Declare_File("Element/Mountain/Configuration/Source"),
				Declare_File("Element/Rest/Configuration/Source/Rewrite/Program/Payload/CELExposeAccessor.ts"),
				Declare_Digest("Target/Knowledge.redb#Contract.Service"),
				Declare_Digest("Target/Knowledge.redb#Contract.Schema"),
			],

			Run:crate::Validate::Registry::Service_Graph,
		},
		Validator {
			Name:"oxc-facade",

			Description:"OXC parser facade boundaries",

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Oxc_Facade.rs"),
				Declare_File("Element/Maintain/Configuration/Validate/Baseline/oxc-facade.json"),
				Declare_File("Element"),
				Declare_File("Substrate"),
			],

			Run:crate::Validate::Check::Oxc_Facade::Run,
		},
		Validator {
			Name:"acronym-naming",

			Description:"Canonical acronym casing in first-party names",

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Acronym_Naming.rs"),
				Declare_File("Element/Maintain/Configuration/Validate/Baseline/acronym-naming.json"),
				Declare_File("Element"),
				Declare_File("Substrate"),
				Declare_File("Documentation"),
			],

			Run:crate::Validate::Check::Acronym_Naming::Run,
		},
		Validator {
			Name:"dependency-graph",

			Description:"Dependency graph policy and layering",

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Dependency_Graph.rs"),
				Declare_File("Element/Maintain/Configuration/Validate/Baseline/dependency-graph.json"),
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
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Dependency_Pins.rs"),
				Declare_File("Cargo.toml"),
				Declare_File("package.json"),
				Declare_File(".nvmrc"),
				Declare_File("Element/Rest/package.json"),
				Declare_File("pnpm-workspace.yaml"),
				Declare_File("pnpm-lock.yaml"),
				Declare_File(".gitmodules"),
				Declare_File("Dependency/Microsoft/Dependency/Editor/product.json"),
				Declare_File("Dependency/Microsoft/Dependency/Editor/package.json"),
				Declare_File("Dependency/Microsoft/Dependency/Editor/.nvmrc"),
				Declare_File("Element/Maintain/Configuration/Source/Dependency"),
			],

			Run:crate::Validate::Check::Dependency_Pins::Run,
		},
		Validator {
			Name:"test-applicability",

			Description:"Upstream test applicability overlay and owners",

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Test_Applicability.rs"),
				Declare_File("Element/Rest/Test/Upstream/Applicability/land.json"),
			],

			Run:crate::Validate::Check::Test_Applicability::Run,
		},
		Validator {
			Name:"inventory-drift",

			Description:"Authored inventory drift",

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Inventory_Drift.rs"),
				Declare_File("Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts"),
				Declare_File("Element/Wind/Source/Transport/Generated/DispatchGraph.ts"),
				Declare_File("Element/Mountain/Configuration/Generated/Rest/EffectClaims.rs"),
				Declare_File("Element/Maintain/Derive/Source/Transport/Policy/Pin/EffectClaimCount.rs"),
				Declare_File("Element/Sky/Source/Generated/Asset/Themes.ts"),
				Declare_File("Substrate/Hosted/Source/MIME/FromExtension.rs"),
				Declare_File("Element/Mountain/Configuration/Generated/Asset/Tables.rs"),
				Declare_File("Element/Maintain/Runtime/Source/Runtime/Walk/Skip"),
				Declare_File("Element/Maintain/Configuration/Source/Gate/Shell/Skip.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Run/Lifecycle/Process/Orchestrate/Launch/Watcher/Skip.rs"),
				Declare_File("Element/Exchange/Configuration/Source/Atlas/Skip.rs"),
				Declare_File("Element/Water/Research/Keys/Source/Boundary/Contract/Skip.rs"),
				Declare_File("Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Swallow.rs"),
				Declare_Digest("Target/Knowledge.redb#DerivedContributionRegistry"),
				Declare_Digest("Target/Knowledge.redb#DerivedMainThreadProtocol"),
			],

			Run:crate::Validate::Check::Inventory_Drift::Run,
		},
		Validator {
			Name:"generator-scripts",

			Description:"No maintained generator or wrapper scripts under Element",

						Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Generator_Scripts.rs"),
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
			Name:"json-boundary",

			Description:"JSON is only used at wire, fixture or report boundaries",

						Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/JSON_Boundary.rs"),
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
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Boundary_Tokens.rs"),
				Declare_File("Element/Cocoon/Source/Protocol/Reverse"),
				Declare_File("Element/Cocoon/Source/Protocol/Server"),
				Declare_File("Element/Cocoon/Source/Protocol/Relay"),
				Declare_File("Element/Cocoon/Source/Protocol/Drive"),
				Declare_File("Element/Cocoon/Source/Debug/Server"),
				Declare_File("Element/Cocoon/Source/Configuration"),
				Declare_File("Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Worker/Entry"),
				Declare_File("Element/Wind/Source/Service/gRPCChannelClient"),
				Declare_File("Element/Wind/Source/Transport/Codec"),
				Declare_File("Element/Wind/Source/Service/MistWebSocketTransport"),
				Declare_File("Element/Sky/Source/Function/Sky/Bridge"),
				Declare_File("Element/Sky/Source/Function/RestBundle"),
				Declare_File("Element/Rest/Configuration/Source/Rewrite/Polyfill"),
				Declare_File("Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol"),
				Declare_File("Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Handler"),
				Declare_File("Element/Mountain/Configuration/Source/IPC/ChannelServer"),
				Declare_File("Element/Mountain/Configuration/Source/IPC/TauriIPCServer"),
				Declare_File("Element/Mountain/Configuration/Source/Vine/Server"),
			],

			Run:crate::Validate::Check::Boundary_Tokens::Run,
		},
		Validator {
			Name:"certificate-literals",

			Description:"Certificates are built and rendered through Hosted::Provenance::Emit, not literal builders",

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Certificate_Literals.rs"),
				Declare_File("Element/Maintain/Configuration/Source/"),
				Declare_File("Element/Maintain/Derive/Source"),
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
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Silent_Failure.rs"),
				Declare_File("Element/Maintain/Configuration/Validate/Baseline/silent-failure.json"),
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
				Declare_File("Element/Mountain/Configuration/Source/Environment/Transport"),
				Declare_File("Element/Mountain/Configuration/Source/Environment/Interface"),
			],

			Run:crate::Validate::Check::Silent_Failure::Run,
		},
		Validator {
			Name:"main-thread-policy",

			Description:"MainThread protocol policy invariants",

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/MainThreadPolicy.rs"),
				Declare_File("Element/Maintain/Codegen/Source/Generator/MainThreadProtocol"),
				Declare_Digest("Target/Knowledge.redb#Upstream.VSCodeProtocol"),
				Declare_Digest("Target/Knowledge.redb#DerivedMainThreadProtocol"),
			],

			Run:crate::Validate::Check::MainThreadPolicy::Run,
		},
		Validator {
			Name:"ownership",

			Description:"Generated artifact ownership map, declared consumers, internal-JSON drift and relative size budgets/ratchets",

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Ownership"),
				Declare_File("Element/Maintain/Configuration/Source/Ownership.rs"),
				Declare_File("Element/Maintain/Configuration/Ownership/SizeBaseline.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Registry.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Registry"),
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/JSON_Boundary.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Bundle_DCE.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Silent_Failure.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Build/Driver/CLI/Size"),
				Declare_File("Element/Maintain/Configuration/Source/Build/Resolution/WorkspaceTopology"),
				Declare_File("Substrate/Hosted/Source/Cache/Shared.rs"),
				Declare_File("Substrate/Hosted/Source/Stage/Budget.rs"),
				Declare_File(".config/land/generated"),
				Declare_Owner("Maintain"),
				Declare_Owner("Water"),
				Declare_Owner("Exchange"),
				Declare_Owner("Common"),
			],

			Run:crate::Ownership::Check::Validate,
		},
		Validator {
			Name:"build-order",

			Description:"Build-order producer/stage dependency graph: acyclic and no new unowned generated inputs",

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Build/Order.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Build/Order"),
				Declare_File("Element/Maintain/Configuration/Source/Registry.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Registry"),
				Declare_File(".config/land/generated"),
			],

			Run:crate::Build::Order::Validate,
		},
		Validator {
			Name:"workspace-topology",

			Description:"Workspace topology projection: package exports/dependencies, tsconfig paths, source aliases, Cargo members/workspace dependencies and ownership inputs",

						Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Build/Resolution/WorkspaceTopology"),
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
				Declare_File("Element/Common/TypeScript/Generated/WorkspaceTopology/WorkspaceTopology.ts"),
				Declare_File("Element/Maintain/Configuration/Generated/WorkspaceTopology/WorkspaceTopology.rs"),
			],

			Run:crate::Build::Resolution::WorkspaceTopology::Check::Validate,
		},
		Validator {
			Name:"environment-registry",

			Description:"Environment registry rows are unique and raw std::env::var/process.env reads stay ratcheted outside Hosted::Environment::Read (the raw-read scan/baselines are owned by Build_Env_Read_Check)",

						Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Environment_Registry.rs"),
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
				Declare_File("Element/Maintain/Configuration/Source/VerificationMatrix"),
				Declare_File("Element/Maintain/Configuration/Source/VerificationMatrix.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Registry.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Registry"),
				Declare_File("Element/Maintain/Configuration/Source/Test/Scenario/Builtin.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Test/Scenario/Definition"),
			],

			Run:crate::Validate::Check::Verification_Matrix::Run,
		},
		Validator {
			Name:"object-ownership",

			Description:"Per-object ownership family contract, runtime registries, generated projections and command-id uniqueness",

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Object_Ownership.rs"),
				Declare_File("Element/Maintain/Codegen/Source/Generator/ObjectOwnership.rs"),
				Declare_File("Element/Common/Configuration/Source/Generated/ObjectOwnership.rs"),
				Declare_File("Element/Common/TypeScript/Generated/ObjectOwnership.ts"),
				Declare_File("Element/Mountain/Configuration/Generated/Rest/Commands.rs"),
				Declare_File("Element/Rest/Configuration/Generated/ContributionRegistry.rs"),
				Declare_File("Element/Common/Configuration/Source/ObjectOwnership"),
			],

			Run:crate::Validate::Check::Object_Ownership::Run,
		},
		Validator {
			Name:"readiness-literals",

			Description:"Readiness timeout/retry values come from the authored policy and raw polling timers are ratcheted",

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Readiness_Literals.rs"),
				Declare_File("Element/Common/TypeScript/Function/CoordinateReadiness.ts"),
				Declare_File("Element/Sky/Source/Function/Sky/Bridge"),
				Declare_File("Element/Sky/Source/Workbench/Boot/Function"),
				Declare_File("Element/Cocoon/Source/Protocol/Relay/Function/Flow/Limits.ts"),
				Declare_File("Element/Cocoon/Source/Protocol/Server/Function/ExtHost/DocumentRelayReadiness.ts"),
				Declare_File("Element/Cocoon/Source/Telemetry/OTLPBridge/Function/CaptureSpan.ts"),
				Declare_File("Element/Cocoon/Source/Protocol/Reverse/Language/Feature/Function/RetryMissingDocument.ts"),
				Declare_File("Element/Cocoon/Source/Protocol/EditorFlow/Editor/Function/ResolveEditorIDForURI.ts"),
				Declare_File("Element/Cocoon/Source/Protocol/Relay/Function/Transport/CreateRelay.ts"),
				Declare_File("Element/Cocoon/Source/Protocol/ReverseDefaults/Function/WaitForExtensionHostStorageFlush.ts"),
				Declare_File("Element/Cocoon/Source/Protocol/Server/Function/Notification/RelayNotificationToMountain.ts"),
				Declare_File("Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Main.ts"),
				Declare_File("Element/Mountain/Configuration/Source/Binary/Host/DebugREPL/Forms"),
				Declare_File("Element/Mountain/Configuration/Source/Environment/Transport/IPCProvider/ReactorBestEffort/Config.rs"),
				Declare_File("Element/Mountain/Configuration/Source/Environment/Workspace/SearchProvider/Helpers/SearchLane.rs"),
			],

			Run:crate::Validate::Check::Readiness_Literals::Run,
		},
		Validator {
			Name:"port-channel-literals",

			Description:"Fixed endpoint ports and canonical channel wires come from generated owners, not raw literals",

						Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Port_Channel_Literals.rs"),
				Declare_File("Element"),
				Declare_File("Substrate"),
				Declare_File("Element/Common/Configuration/Source/Endpoint/Table.rs"),
				Declare_File("Element/Common/Configuration/Source/Workbench/IPC/Channel.rs"),
				Declare_File("Element/Common/Configuration/Source/Workbench/IPC/SkyEvent.rs"),
				Declare_File("Element/Wind/Source/IPC/Channel.ts"),
				Declare_File("Element/Wind/Source/IPC/SkyEvent.ts"),
			],

			Run:crate::Validate::Check::Port_Channel_Literals::Run,
		},
		Validator {
			Name:"duplicate-identity",

			Description:"Provider-registration, ownership, channel and static DOM identity tables carry one row per key",

						Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Duplicate_Identity.rs"),
				Declare_File("Element/Maintain/Codegen/Source/Generator/ObjectOwnership.rs"),
				Declare_File("Element/Maintain/Codegen/Source/Generator/SkyBridgeAdapters.rs"),
				Declare_File("Element/Maintain/Codegen/Source/Sync.rs"),
				Declare_File("Element/Common/TypeScript/Generated/ProviderRegistration/ProviderRegistration.ts"),
				Declare_File("Element/Common/TypeScript/Generated/ObjectOwnership.ts"),
				Declare_File("Element/Wind/Source/IPC/Channel.ts"),
				Declare_File("Element/Wind/Source/IPC/SkyEvent.ts"),
				Declare_File("Element/Sky/Source/Function/Generated/SkyChannels.ts"),
				Declare_File("Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters"),
				Declare_File("Element/Common/Configuration/Source/Provider/Registration.rs"),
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
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Doc_Links.rs"),
				Declare_File("*.md"),
				Declare_File("Documentation/*.md"),
				Declare_File("Documentation/**/*.md"),
				Declare_File("Element/*.md"),
				Declare_File("Element/**/*.md"),
				Declare_File("Substrate/*.md"),
				Declare_File("Substrate/**/*.md"),
				Declare_File("Element/**/Generated/**"),
				Declare_File(".config/land/generated"),
				Declare_File("Element/Maintain/Configuration/Source/Registry.rs"),
				Declare_File("Element/Maintain/Configuration/Source/Registry"),
			],

			Run:crate::Validate::Check::Doc_Links::Run,
		},
		Validator {
			Name:"session-scope",

			Description:"Module-level mutable maps in bridge/relay paths are registered session state or ratcheted legacy rows",

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Session_Scope.rs"),
				Declare_File("Element/Cocoon/Source/Protocol/Relay"),
				Declare_File("Element/Cocoon/Source/Protocol/Server"),
				Declare_File("Element/Cocoon/Source/Protocol/EditorFlow"),
				Declare_File("Element/Cocoon/Source/Protocol/Ownership"),
				Declare_File("Element/Wind/Source/Function/MessagePort"),
				Declare_File("Element/Wind/Source/FileSystem/Implementation"),
				Declare_File("Element/Sky/Source/Function/Sky/Bridge"),
				Declare_File("Element/Mountain/Configuration/Source/Environment/Runtime/TerminalProvider"),
				Declare_File("Element/Mountain/Configuration/Source/Environment/Transport/StorageProvider"),
				Declare_File("Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState"),
				Declare_File("Element/Mountain/Configuration/Source/ProcessManagement/CocoonManagement"),
				Declare_File("Substrate/Hosted/Source/SessionScope.rs"),
				Declare_File("Element/Common/TypeScript/Function/SessionScope.ts"),
			],

			Run:crate::Validate::Check::Session_Scope::Run,
		},
		Validator {
			Name:"execution-spawn",

			Description:"Raw spawn, runtime, pool and process construction live in Hosted::Execution, not per-Element sites",

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Execution_Spawn.rs"),
				Declare_File("Element"),
				Declare_File("Substrate"),
			],

			Run:crate::Validate::Check::Execution_Spawn::Run,
		},
		Validator {
			Name:"reload-lifecycle",

			Description:"Reload and restart flows use the ordered lifecycle owner phases",

			Inputs:&[
				Declare_File("Element/Maintain/Configuration/Source/Validate/Check/Reload_Lifecycle.rs"),
				Declare_File("Element/Mountain/Configuration/Source/RunTime/Lifecycle"),
				Declare_File("Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/ExtensionHost/StarterKill.rs"),
				Declare_File("Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/NativeHost/Host/Process/Relaunch.rs"),
				Declare_File("Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Editor/Workspaces/EnterWorkSpace.rs"),
				Declare_File("Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/ExtensionHost/DebugServiceReload/Dispatch/Fn.rs"),
			],

			Run:crate::Validate::Check::Reload_Lifecycle::Run,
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

/// Look up a catalog derivation by domain id.
pub fn Find_Derivation(ID:&str) -> Option<&'static Derivation> {
	Derivations().iter().find(|Each| Each.ID == ID)
}

/// Registry-backed CLI verbs derived from `Codegen`, `Derivations` and the
/// `Verb` of every derivation row.
pub fn Cli_Verbs() -> Vec<Cli_Verb> {
	let mut Out:Vec<Cli_Verb> = vec![
		Cli_Verb {
			Name:"Codegen",

			Description:"Run one code generator over the tree",

			Kind:Cli_Kind::Codegen,
		},
		Cli_Verb {
			Name:"Derivations",

			Description:"List, emit or check the registered derivation domains",

			Kind:Cli_Kind::Derivations,
		},
	];

	for Each in Derivations() {
		if Each.Verb.is_empty()
			|| Out.iter().any(|Known| Known.Name == Each.Verb)
		{
			continue;
		}

		Out.push(Cli_Verb {
			Name:Each.Verb,
			Description:Each.Description,
			Kind:Cli_Kind::Domain,
		});
	}

	Out
}

/// Codegen help rows: every verb spelling with its registry description in
/// enum order. `Codegen::Engine::Verb::Enum` doc comments must equal these.
pub fn Codegen_Help() -> Vec<(&'static str, &'static str)> {
	let mut Rows:Vec<&'static Codegen_Verb> = Codegen_Verbs().iter().collect();

	Rows.sort_by_key(|Each| Each.Enum_Order);

	Rows.into_iter().map(|Each| (Each.Name, Each.Description)).collect()
}

fn Strings(Values:&[&'static str]) -> Vec<serde_json::Value> {
	Values
		.iter()
		.map(|Each| serde_json::Value::String((*Each).to_string()))
		.collect()
}

/// Render one `Generators[]` row.
pub fn Generator_Value(Row:&Generator) -> serde_json::Value {
	serde_json::json!({
		"Certificate":Row.Certificate,
		"CertificatePolicy":Row.Certificate_Policy,
		"Effect":Row.Effect,
		"Gate":Row.Gate,
		"ID":Row.ID,
		"Inputs":Strings(Row.Inputs),
		"Model":Row.Model,
		"Outputs":Strings(Row.Outputs),
		"Owner":Row.Owner,
		"Policy":Row.Policy,
		"Producer":Row.Producer,
		"Regen":Row.Regen,
		"Renderer":Row.Renderer,
		"Schema":Row.Schema,
		"Source":Row.Source,
		"Status":Row.Status,
		"Version":Row.Version,
	})
}

/// Render one `Artifacts[]` row.
pub fn Ledger_Value(Row:&Ledger_Row) -> serde_json::Value {
	serde_json::json!({
		"Certificate":Row.Certificate,
		"CertificatePolicy":Row.Certificate_Policy,
		"Domain":Row.Domain,
		"Gate":Row.Gate,
		"ID":Row.ID,
		"Inputs":Strings(Row.Inputs),
		"Outputs":Strings(Row.Outputs),
		"Policy":Row.Policy,
		"Producer":Row.Producer,
		"Regen":Row.Regen,
		"Schema":Row.Schema,
		"Source":Row.Source,
		"Version":Row.Version,
	})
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

fn Compare_Artifact_Projection(
	Findings:&mut Vec<Finding>,

	Recorded:&crate::Registry::Ledger::Row::Struct,

	Row:&Ledger_Row,
) {
	for (Field, Expected, Actual) in [
		("ID", Row.ID.to_string(), Recorded.ID.clone()),
		("Domain", Row.Domain.to_string(), Recorded.Owner.clone()),
		("Producer", Row.Producer.to_string(), Recorded.Producer.clone()),
		("Source", Row.Source.to_string(), Recorded.Source.clone()),
		("Version", Row.Version.to_string(), Recorded.Version.clone()),
		("Schema", Row.Schema.to_string(), Recorded.Schema.clone()),
		(
			"Certificate",
			Row.Certificate.to_string(),
			Recorded.Certificate.clone(),
		),
		(
			"CertificatePolicy",
			Row.Certificate_Policy.to_string(),
			Recorded.CertificatePolicy.clone(),
		),
		("Regen", Row.Regen.to_string(), Recorded.Regen.clone()),
		("Policy", Row.Policy.to_string(), Recorded.Policy.clone()),
		("Gate", Row.Gate.to_string(), Recorded.Gate.clone()),
		("Inputs", Row.Inputs.join(", "), Recorded.Inputs.join(", ")),
		("Outputs", Row.Outputs.join(", "), Recorded.Outputs.join(", ")),
	] {
		if Actual != Expected {
			Push(
				Findings,
				"LedgerRowDrift",
				format!(
					"artifact row `{}` field `{Field}`: registry `{Expected}` != ledger `{Actual}`",
					Row.ID
				),
				Some(Row.ID),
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
			crate::Registry::Findings()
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
			let Matches:Vec<&crate::Registry::Ledger::Row::Struct> = Ledger
				.Generators
				.iter()
				.filter(|Value| Value.ID == Row.Ledger.ID)
				.collect();

			match Matches.len() {
				0 => {
					Push(
						&mut Findings,
						"LedgerRowMissing",
						format!(
							"generation ledger Generators has no row for catalog domain `{}` (ledger id `{}`)",
							Row.ID, Row.Ledger.ID
						),
						Some(Row.ID),
					)
				},

				1 => {
					Compare_Artifact_Projection(
						&mut Findings,
						Matches[0],
						&Row.Ledger,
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

	let mut Seen_Generators:BTreeSet<&'static str> = BTreeSet::new();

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

		let Expected = crate::Provenance::Contract::Expected_Certificate_Policy(
			&Outputs,
			Row.Certificate,
			Row.Gate,
		);

		if !crate::Provenance::Contract::Certificate_Policy_Allowed(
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
					if Verb.Ledger_ID != Row.ID {
						Push(
							&mut Findings,
							"GeneratorVerbLedgerMismatch",
							format!(
								"generator `{}` verb `{}` owns ledger id `{}`",
								Row.ID, Row.Verb, Verb.Ledger_ID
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

	let mut Seen_Derivations:BTreeSet<&'static str> = BTreeSet::new();

	let mut Seen_Ledger:BTreeSet<&'static str> = BTreeSet::new();

	for Row in Derivations() {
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

		if !crate::Provenance::Contract::Policy_Allowed(Ledger.Policy) {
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
				crate::Provenance::Contract::Expected_Policy(&Outputs);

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
				crate::Provenance::Contract::Expected_Certificate_Policy(
					&Outputs,
					Ledger.Certificate,
					Ledger.Gate,
				);

			if !crate::Provenance::Contract::Certificate_Policy_Allowed(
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

	// Codegen verbs: enum variants, names, order, operations and ledger links.
	let mut Seen_Verbs:BTreeSet<&'static str> = BTreeSet::new();

	let mut Seen_Enum_Order:BTreeSet<u8> = BTreeSet::new();

	let mut Seen_Operation_Order:BTreeSet<u8> = BTreeSet::new();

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

				if !Verb.Ledger_ID.is_empty() {
					Push(
						&mut Findings,
						"CodegenNonOperationLedger",
						format!(
							"non-operation codegen verb `{}` claims ledger id `{}`",
							Verb.Name, Verb.Ledger_ID
						),
						Some(Verb.Name),
					);
				}
			},
		}

		if !Verb.Ledger_ID.is_empty() {
			let Matches = Generators()
				.iter()
				.filter(|Each| {
					Each.ID == Verb.Ledger_ID && Each.Verb == Verb.Name
				})
				.count();

			if Matches != 1 {
				Push(
					&mut Findings,
					"CodegenLedgerLink",
					format!(
						"codegen verb `{}` ledger id `{}` has {Matches} matching generator rows, expected 1",
						Verb.Name, Verb.Ledger_ID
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
	let mut Seen_Gates:BTreeSet<&'static str> = BTreeSet::new();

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

	let mut Seen_Validators:BTreeSet<&'static str> = BTreeSet::new();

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

	let Derivation_Gate_Source = include_str!("Gate/Derivation.rs");

	for Row in Derivations() {
		let Gate = Row.Ledger.Gate;

		if !(Seen_Gates.contains(Gate)
			|| Seen_Validators.contains(Gate)
			|| (Gate_Source.contains(&format!("\"{Gate}\""))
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

	// Catalog behavior must match the registry's domain id/version for every
	// row.
	let Behaviors = crate::Derivation::Catalog::Behavior_Domain_IDs();

	let mut Seen_Behaviors:BTreeSet<&'static str> = BTreeSet::new();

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

	let mut Seen_Cli:BTreeSet<&'static str> = BTreeSet::new();

	for Each in Cli_Verbs() {
		if Each.Name.is_empty() || !Seen_Cli.insert(Each.Name) {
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

/// Machine-readable registry projection for consumers that previously kept
/// hand-maintained lists.
pub fn JSON() -> serde_json::Value {
	serde_json::json!({
		"Cli_Verbs":Cli_Verbs()
			.iter()
			.map(|Each| serde_json::json!({
				"Description":Each.Description,
				"Kind":format!("{:?}", Each.Kind),
				"Name":Each.Name,
			}))
			.collect::<Vec<_>>(),
		"Codegen_Verbs":Codegen_Verbs()
			.iter()
			.map(|Each| serde_json::json!({
				"Description":Each.Description,
				"Enum_Order":Each.Enum_Order,
				"Ledger_ID":Each.Ledger_ID,
				"Name":Each.Name,
				"Non_Operation":Each.Non_Operation,
				"Operation_Order":Each.Operation_Order,
			}))
			.collect::<Vec<_>>(),
		"Derivations":Derivations()
			.iter()
			.map(|Each| serde_json::json!({
				"Description":Each.Description,
				"ID":Each.ID,
				"Ledger":Ledger_Value(&Each.Ledger),
				"Verb":Each.Verb,
				"Version":Each.Version,
			}))
			.collect::<Vec<_>>(),
		"Gates":Derivation_Gates()
			.iter()
			.map(|Each| serde_json::json!({
				"Description":Each.Description,
				"Inputs":Inputs_JSON(Each.Inputs),
				"Name":Each.Name,
			}))
			.collect::<Vec<_>>(),
		"Generators":Generators().iter().map(Generator_Value).collect::<Vec<_>>(),
		"Schema":Schema,
		"Validators":Validators()
			.iter()
			.map(|Each| serde_json::json!({
				"Description":Each.Description,
				"Inputs":Inputs_JSON(Each.Inputs),
				"Name":Each.Name,
			}))
			.collect::<Vec<_>>(),
	})
}

fn Inputs_JSON(Inputs:&[Input_Declaration]) -> Vec<serde_json::Value> {
	Inputs
		.iter()
		.map(|Each| {
			serde_json::json!({
				"Kind":Each.Kind.Label(),
				"Value":Each.Value,
			})
		})
		.collect()
}

fn Run_Product(Root:&Path, DryRun:bool) -> Type<bool> {
	::Codegen::Product::Merge::Fn::Fn(Root, DryRun)
		.map(|Each| Each.Changed)
}

fn Run_Identity(Root:&Path, DryRun:bool) -> Type<bool> {
	::Codegen::Generator::Identity::Fn::Fn(Root, DryRun)
}

fn Run_Endpoint(Root:&Path, DryRun:bool) -> Type<bool> {
	::Codegen::Generator::Endpoint::Fn(Root, DryRun)
}

fn Run_Sync(Root:&Path, DryRun:bool) -> Type<bool> {
	::Codegen::Sync::Run::Fn::Fn(Root, DryRun)
}

fn Run_Contract(Root:&Path, DryRun:bool) -> Type<bool> {
	::Codegen::Engine::Contract::Fn::Fn(Root, DryRun)
}

fn Run_Reconcile(Root:&Path, _DryRun:bool) -> Type<bool> {
	crate::Codegen::Engine::Reconcile::Fn(Root)
}

fn Run_Tier(Root:&Path, DryRun:bool) -> Type<bool> {
	::Codegen::Output::Tier::Fn::Fn(Root, DryRun)
}

fn Run_DirectoryFence(Root:&Path, DryRun:bool) -> Type<bool> {
	::Codegen::Generator::DirectoryFence::Fn::Fn(Root, DryRun)
}

fn Run_Reverse(Root:&Path, DryRun:bool) -> Type<bool> {
	::Codegen::Generator::Reverse::Fn::Fn(Root, DryRun)
}

fn Run_MainThreadProtocol(Root:&Path, DryRun:bool) -> Type<bool> {
	::Codegen::Generator::MainThreadProtocol::Fn(Root, DryRun)
}

fn Run_SkyBridgeAdapters(Root:&Path, DryRun:bool) -> Type<bool> {
	::Codegen::Generator::SkyBridgeAdapters::Fn(Root, DryRun)
}

fn Run_Services(Root:&Path, DryRun:bool) -> Type<bool> {
	::Codegen::Generator::Services::Run::Fn(Root, DryRun)
}

fn Run_Transport(Root:&Path, DryRun:bool) -> Type<bool> {
	::Codegen::Output::Transport::Fn::Fn(Root, DryRun)
}

fn Run_DTO(Root:&Path, DryRun:bool) -> Type<bool> {
	::Codegen::Generator::DTO::Fn::Fn(Root, DryRun)
}

fn Run_Profiles(Root:&Path, DryRun:bool) -> Type<bool> {
	crate::Template::Profiles::Project::Fn(Root, DryRun)
		.map_err(::Generator::Runtime::Error::Enum::Refused)
}

fn Run_DiagnosticRegistry(Root:&Path, DryRun:bool) -> Type<bool> {
	::Codegen::Generator::DiagnosticRegistry::Fn(Root, DryRun)
}

fn Run_EnvironmentRegistry(Root:&Path, DryRun:bool) -> Type<bool> {
	::Codegen::Generator::EnvironmentRegistry::Fn(Root, DryRun)
}

fn Run_URISchemeRegistry(Root:&Path, DryRun:bool) -> Type<bool> {
	::Codegen::Generator::URISchemeRegistry::Fn(Root, DryRun)
}

fn Run_TerminalRegistry(Root:&Path, DryRun:bool) -> Type<bool> {
	::Codegen::Generator::TerminalRegistry::Fn(Root, DryRun)
}

fn Run_ValueConverters(Root:&Path, DryRun:bool) -> Type<bool> {
	::Codegen::Generator::ValueConverters::Fn(Root, DryRun)
}

fn Run_ObjectOwnership(Root:&Path, DryRun:bool) -> Type<bool> {
	::Codegen::Generator::ObjectOwnership::Fn(Root, DryRun)
}

fn Run_PathLayout(Root:&Path, DryRun:bool) -> Type<bool> {
	::Codegen::Generator::PathLayout::Fn(Root, DryRun)
}

fn Run_EnvironmentDescriptor(Root:&Path, DryRun:bool) -> Type<bool> {
	::Codegen::Generator::EnvironmentDescriptor::Fn(Root, DryRun)
}

use std::{collections::BTreeSet, path::Path};

use clap::ValueEnum;
use Hosted::Derivation::{Finding, Severity};

use ::Generator::Runtime::Error::Result::Type;
