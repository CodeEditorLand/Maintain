//! # BuildVariable: the environment variable names the build argument set reads
//!
//! Classification (Container/Carrier/Ontology): build mechanism descriptor -
//! environment variable names are typed value Atoms, not Container rows.
//!
//! ## Contract
//!
//! - `Schema index`: declares `Build` (compiler, feature and dependency
//!   variables), `Flavour` (build flavour variables), `Identity` (directory,
//!   name and prefix variables) and `Node` (Node.js environment and version
//!   variables).
//! - `MUST` keep every variable name as its shipped literal.
//!
//! ## Limits
//!
//! - Declaration only: each child owns its own literal; `BuildArgument` reads
//!   them as clap environment names.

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

pub mod Build;

pub mod Flavour;

pub mod Identity;

pub mod Node;
