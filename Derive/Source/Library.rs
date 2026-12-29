//! # Derive: the self-contained source-derivation leaf of Maintain
//!
//! ## Contract
//!
//! - Declares the projection contexts that turn one upstream source module into
//!   owned facts and the behavioural IR without depending on Maintain's
//!   registry, CLI or build driver: `Channel`, `Command`, `Diff`, `Discard`,
//!   `DTO`, `Editor`, `Define`, `FactKeys`, `Handler`, `Implementation::Path`,
//!   `IPC`, `Provider`, `Registration`, `Relay`, `Reverse`, `Run`, `Runtime`,
//!   `SkyChannel`, `Stub`, `Table`, `Track` and `Transport`.
//! - `MUST` keep every context reachable from `Maintain` through the external
//!   crate path (`::Derive::<Context>`); the `Implementation` leaf crate owns
//!   the ledger derivation and Maintain owns the registry/CLI/build wiring.
//! - `MUST NOT` depend on `Maintain`; this crate sits below Maintain so a
//!   change to a Maintain generator, validator or driver never recompiles the
//!   derivation cluster, and a change to one context recompiles only this
//!   crate and its dependents.
//! - `Lexeme` registers the local `M!` lexeme name against the shared Factory
//!   lexicon; it owns no shape.
//!
//! ## Limits
//!
//! - Nothing at this level: crate root; each context owns its own contract.
//! - Does not own dispatch, registry rows, CLI verbs, gates or write policy;
//!   `Maintain` keeps those owners.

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

#[macro_use]
pub mod Lexeme;

pub mod Channel;

pub mod Command;

pub mod Diff;

pub mod Discard;

pub mod DTO;

pub mod Editor;

pub mod Define;

pub mod FactKeys;

pub mod Handler;

pub mod Implementation;

pub mod IPC;

pub mod Provider;

pub mod Registration;

pub mod Relay;

pub mod Reverse;

pub mod Run;

pub mod Runtime;

pub mod SkyChannel;

pub mod Stub;

pub mod Table;

pub mod Track;

pub mod Transport;
