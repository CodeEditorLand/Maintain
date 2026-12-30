//! # Codegen::Engine::Verb: the closed set of code-generation operations
//!
//! ## Contract
//!
//! - `Enum`: the closed set of codegen operations, including `DirectoryFence`;
//!   each variant is a selectable CLI operation.
//! - `MUST` each variant state its `#[value(name = "...")]` spelling
//!   (mechanism: explicit attribute per variant).
//! - Refuses a free-form operation name when clap parses the argument
//!   (mechanism: `ValueEnum` over these variants).
//!
//! ## Limits
//!
//! - Names the operation only, never its behaviour; `Codegen::Engine::Run::Fn`
//!   dispatches and each generator owns its work.
//! - Does not define the flag set; `CLI::Verb::Enum` carries `DryRun` and
//!   `Check`.
//!
//! Because: one enum lets `Codegen::Engine::Run::Fn` match exhaustively, so a
//! new generator cannot be parsed and silently ignored.

/// One code-generation operation the `Codegen` verb dispatches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Enum {
	/// Merge the `Product*` variables into `product.json`.
	#[value(name = "Product")]
	Product,

	/// Emit the typed identity and fan the product document out.
	#[value(name = "Identity")]
	Identity,

	/// Emit the Rust and TypeScript fixed-endpoint constants from the Common
	/// endpoint table.
	#[value(name = "Endpoint")]
	Endpoint,

	/// Emit the handler registry and the IPC channel, route, define and stub
	/// mirrors.
	#[value(name = "Sync")]
	Sync,

	/// Extract one upstream operation and write its Plan.
	#[value(name = "Contract")]
	Contract,

	/// Compare the Plan against the Export that claims it.
	#[value(name = "Reconcile")]
	Reconcile,

	/// Emit the Wind tier mirror from the capability table.
	#[value(name = "Tier")]
	Tier,

	/// Emit the three per-owner directory fences from `Runtime::Walk::Skip`.
	#[value(name = "DirectoryFence")]
	DirectoryFence,

	/// Emit the Cocoon reverse route manifest from the committed policy/facts.
	#[value(name = "Reverse")]
	Reverse,

	/// Emit the Sky bridge service-bag declarations from the authored manifest
	/// and the Rest fact rows.
	#[value(name = "Services")]
	Services,

	/// Emit the Rust transport manifest table and the Rust and TypeScript
	/// dispatch graphs from the Rest facts, Common IPC/SkyEvent registries,
	/// the derived ExtHostRPC protocol rows and Maintain reverse, handler and
	/// effect-claim tables.
	#[value(name = "Transport")]
	Transport,

	/// Emit the Sky DTO declarations and Mountain DTO aliases from the Common
	/// DTO family manifest and the Mountain DTO classification.
	#[value(name = "DTO")]
	DTO,

	/// Emit the per-route Cargo profile configs, pairings and aliases.
	#[value(name = "Profiles")]
	Profiles,

	/// Emit the Cocoon MainThread wire, ownership and parameter-shape table
	/// from Rest protocol facts and the authored policy.
	#[value(name = "MainThreadProtocol")]
	MainThreadProtocol,

	/// Emit the Mountain/Vine RPC tables and Vine proto from Rest protocol
	/// facts and the typed protocol policy.
	#[value(name = "Protocol")]
	Protocol,

	/// Emit the Mountain surface table, contract, module index and override
	/// mirror from the upstream surface facts and the typed surface policy.
	#[value(name = "Surface")]
	Surface,

	/// Emit the Mountain ProviderType language-feature surface map from the
	/// upstream schema and protocol facts and the typed policy.
	#[value(name = "LanguageFeatureSurface")]
	LanguageFeatureSurface,

	/// Emit the typed Sky bridge adapter module (registration tables, DTO
	/// decoders, handle map and owner guards) from Rest protocol facts, the
	/// generated MainThreadProtocol rows and the authored bridge policy.
	#[value(name = "SkyBridgeAdapters")]
	SkyBridgeAdapters,

	/// Emit the generated TypeScript diagnostic code registry from the Hosted
	/// authored rows.
	#[value(name = "DiagnosticRegistry")]
	DiagnosticRegistry,

	/// Emit the typed Rust and TypeScript environment accessors from the Hosted
	/// environment-variable registry.
	#[value(name = "EnvironmentRegistry")]
	EnvironmentRegistry,

	/// Emit the Rust and TypeScript URI-scheme registry projections from the
	/// Common URI-scheme table.
	#[value(name = "URISchemeRegistry")]
	URISchemeRegistry,

	/// Emit the Rust and TypeScript terminal registry projections from the
	/// Common terminal table.
	#[value(name = "TerminalRegistry")]
	TerminalRegistry,

	/// Emit the Rust wire converters and TypeScript upstream converters from
	/// the Common value-type conversion table.
	#[value(name = "ValueConverters")]
	ValueConverters,

	/// Emit the Rust and TypeScript per-object ownership projections from the
	/// Common object-ownership table.
	#[value(name = "ObjectOwnership")]
	ObjectOwnership,

	/// Emit the TypeScript path-layout projection from the Common path-layout
	/// table.
	#[value(name = "PathLayout")]
	PathLayout,

	/// Emit the TypeScript environment-descriptor projection from the Mountain
	/// descriptor schema and the Common path layout.
	#[value(name = "EnvironmentDescriptor")]
	EnvironmentDescriptor,
}

use clap::ValueEnum;
