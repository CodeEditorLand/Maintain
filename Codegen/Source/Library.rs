//! # Codegen: the code-generation leaf of Maintain
//!
//! ## Contract
//!
//! - Declares the generator contexts moved out of Maintain: `Generator`
//!   (product and protocol generators), `Output` (`Tier` and `Transport`
//!   projections), `Product` (the product document and its merge), `Sync` (the
//!   IPC registry mirrors), `Engine::Contract` (one upstream operation into one
//!   Plan) and `Derivation::DTO` with its `Contract` codec model.
//! - `MUST` keep every generator reachable from `Maintain` through the external
//!   crate path (`::Codegen::<Path>`); Maintain owns dispatch
//!   (`Codegen::Engine::{All, Reconcile, Run, Verb}`), registry rows, CLI verbs
//!   and gates.
//! - `MUST NOT` depend on `Maintain`; this crate sits below Maintain on the
//!   `Generator` support crate plus lower crates, so a change to a Maintain
//!   validator or driver never recompiles the generators.
//! - `Lexeme` registers the local `M!` lexeme name against the shared Factory
//!   lexicon; it owns no shape.
//!
//! ## Limits
//!
//! - Nothing at this level: crate root; each context owns its own contract.
//! - Does not own dispatch, registry rows, CLI verbs, gates or the generator
//!   list; `Maintain` keeps those owners.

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

pub mod Contract;

pub mod Derivation;

pub mod Engine;

pub mod Generator;

pub mod Output;

pub mod Product;

pub mod Sync;
