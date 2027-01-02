//! # Generator: the shared generator support leaf of Maintain
//!
//! ## Contract
//!
//! - Declares the support modules every Maintain generator writes through:
//!   `Runtime::Error` (the one error enum and `Result::ErrorResultType`),
//!   `Codegen::Engine::{Emit, Show, Table}`, `Codegen::Output::Eliminated`,
//!   `Codegen::SemanticTokenLegend` (Sky recorded semantic-token legend renderer),
//!   `TypeCheck`, `Render::Template`, `Fact::{Read, Legacy, Regen_Instruction}`
//!   `Stage` (the stage telemetry and derived-row digest bridge),
//!   `Validate::CheckRow` (the serialisable validator row),
//!   `Provenance::{Contract, Model, Digest}`, `KnowledgeDCE::{Contract, JSON,
//!   Digest}` and `ContributionGraph::Facts::Store_Rows` (the digest-only
//!   ingest and contribution store-row helpers).
//! - `MUST` keep every support module reachable from `Maintain` through the
//!   external crate path (`::Generator::<Path>`); Maintain owns dispatch,
//!   registry rows, CLI verbs, gates and the generator bodies.
//! - `MUST NOT` hold the bulk generation-registry data tables: the lower
//!   `GeneratorRegistry` leaf crate owns them so Generator logic stays free of
//!   data and every consumer reaches the tables through
//!   `::GeneratorRegistry::<Category>::<Item>` with no re-export facade.
//! - `MUST NOT` depend on `Maintain`; this crate sits below Maintain so a
//!   change to a Maintain generator, validator or driver never recompiles the
//!   shared error, write-stage and TypeScript-template support, and a change to
//!   one support module recompiles only this crate and its dependents.
//! - `Lexeme` registers the local `M!` lexeme name against the shared Factory
//!   lexicon; it owns no shape.
//!
//! ## Limits
//!
//! - Nothing at this level: crate root; each module owns its own contract.
//! - Does not own dispatch, registry rows, CLI verbs, gates or the generator
//!   bodies; `Maintain` keeps those owners.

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

pub mod Codegen;

pub mod ContributionGraph;

pub mod Fact;

pub mod Facts;

pub mod KnowledgeDCE;

pub mod Projection;

pub mod Provenance;

pub mod Render;

pub mod Runtime;

pub mod Stage;

pub mod TypeCheck;

pub mod Validate;
