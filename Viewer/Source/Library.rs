//! # Viewer: the ConsoleViewer container, projected and launched
//!
//! ## Contract
//!
//! - `Document`: renders a generated container document through Topcoat.
//! - `Publish`: projects the viewer container's files and launches the stack.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Document` owns rendering and
//!   `Publish` owns projection, build and run.
//!
//! Schema index: `Viewer` declares the viewer-container context and its two
//! children.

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

pub mod Document;

pub mod Publish;
