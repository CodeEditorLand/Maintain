//! # Codegen::Engine::All::Operations: every generator pass, in order
//!
//! ## Contract
//!
//! - `Const`: the ordered list of `(name, operation)` pairs every generator
//!   pass runs. `Plan::Waves` partitions this order into dependency-safe waves;
//!   the list order stays the deterministic changed-name order and the
//!   conflict tie-break. It mirrors the `Operation_Order` of
//!   `Registry::Codegen_Verbs()` exactly (same names, same order); the registry
//!   is the canonical source and `Registry::Validate()` /
//!   `Test/Derivation/Registration.rs` fail on any drift.
//! - `MUST` keep the list in one place; `Build::Driver::Derive::Fn` and
//!   `Gate::Check::Surface::Codegen_Check::Fn` both call this (mechanism: one
//!   `Const`).
//! - `MUST NOT` include `Reconcile`: it compares a Plan with an Export and
//!   generates nothing (mechanism: the const omits it).
//!
//! ## Limits
//!
//! - The declaration stays a `const` slice because clap/`Verb::Enum` variants
//!   are compile-time items; the registry row order is the checked source.

/// Every generator pass, in the order the build runs them.
pub const Const:&[(&str, Verb::Enum)] = &[
	("Product", Verb::Enum::Product),
	("Identity", Verb::Enum::Identity),
	("Endpoint", Verb::Enum::Endpoint),
	("Sync", Verb::Enum::Sync),
	("Contract", Verb::Enum::Contract),
	("Tier", Verb::Enum::Tier),
	("DirectoryFence", Verb::Enum::DirectoryFence),
	("Reverse", Verb::Enum::Reverse),
	("MainThreadProtocol", Verb::Enum::MainThreadProtocol),
	("Protocol", Verb::Enum::Protocol),
	("Surface", Verb::Enum::Surface),
	("LanguageFeatureSurface", Verb::Enum::LanguageFeatureSurface),
	("SkyBridgeAdapters", Verb::Enum::SkyBridgeAdapters),
	("Services", Verb::Enum::Services),
	("Transport", Verb::Enum::Transport),
	("DTO", Verb::Enum::DTO),
	("DiagnosticRegistry", Verb::Enum::DiagnosticRegistry),
	("EnvironmentRegistry", Verb::Enum::EnvironmentRegistry),
	("URISchemeRegistry", Verb::Enum::URISchemeRegistry),
	("TerminalRegistry", Verb::Enum::TerminalRegistry),
	("ValueConverters", Verb::Enum::ValueConverters),
	("ObjectOwnership", Verb::Enum::ObjectOwnership),
	("PathLayout", Verb::Enum::PathLayout),
	("EnvironmentDescriptor", Verb::Enum::EnvironmentDescriptor),
];

use super::super::Verb;
