//! # Codegen::Engine::All::Operations: every generator pass, in order
//!
//! ## Contract
//!
//! - `Const`: the ordered list of `(name, operation)` pairs every generator
//!   pass runs: `Product`, `Identity`, `Sync`, `Contract`, `Tier`,
//!   `SwallowRules`, `Reverse`, `Services`, `Transport` and `DTO`.
//! - `MUST` keep the list in one place; `Build::Driver::Derive::Fn` and
//!   `Gate::Check::Surface::Codegen_Check::Fn` both call this (mechanism: one
//!   `Const`).
//! - `MUST NOT` include `Reconcile`: it compares a Plan with an Export and
//!   generates nothing (mechanism: the const omits it).

/// Every generator pass, in the order the build runs them.
pub const Const:&[(&str, Verb::Enum)] = &[
	("Product", Verb::Enum::Product),
	("Identity", Verb::Enum::Identity),
	("Sync", Verb::Enum::Sync),
	("Contract", Verb::Enum::Contract),
	("Tier", Verb::Enum::Tier),
	("SwallowRules", Verb::Enum::SwallowRules),
	("Reverse", Verb::Enum::Reverse),
	("MainThreadProtocol", Verb::Enum::MainThreadProtocol),
	("Services", Verb::Enum::Services),
	("Transport", Verb::Enum::Transport),
	("DTO", Verb::Enum::DTO),
];

use super::super::Verb;
