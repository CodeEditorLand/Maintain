//! # TemplateCore: the shared Element template primitives leaf
//!
//! ## Contract
//!
//! - Holds the pure template primitives shared by Maintain's Template context
//!   and every consumer without compiling the Profiles/Docs/Run owners: `Stage`
//!   (per-output semantic-digest stage cache), `CargoConfig`, `TsconfigCheck`,
//!   `NPMrc`, `Index` (the Topcoat views and their include_str! assets),
//!   `Render` (one non-live view resolved through a current-thread runtime) and
//!   `Model` (the Element template model).
//! - `MUST` keep the template assets beside their owners
//!   (`CargoConfig/{Head,Tail}.toml`, `TsconfigCheck/Source.json.template`,
//!   `NPMrc/Source.npmrc`, `Index/Heading.md`) and read them through
//!   `include_str!`; no Maintain dependency.
//! - `MUST NOT` re-export another crate's items; consumers reach the modules
//!   through the external crate path `::TemplateCore::<Module>`.
//!
//! ## Limits
//!
//! - Pure primitives only; `Docs`, `Profiles`, `Registry` (the
//!   Grammar::Template! Element registry) and `Run` stay in Maintain's
//!   `Template` context.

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

pub mod CargoConfig;

pub mod Index;

pub mod Model;

pub mod NPMrc;

pub mod Render;

pub mod Stage;

pub mod TsconfigCheck;
