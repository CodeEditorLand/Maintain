//! # Maintain: the Land maintenance library
//!
//! ## Contract
//!
//! - `MUST` declare each bounded context as a module; the root holds module
//!   declarations and crate-wide `allow`s only.
//! - `MUST NOT` re-export any item at any visibility, so the canonical path
//!   stays the name.
//! - `MUST NOT` define a public item at the root.
//!
//! ## Limits
//!
//! - Nothing at this level: crate root; each bounded context owns its contract.
//!
//! Because: callers reach each context by one canonical path instead of a
//! facade.
//!
//! Crate root: `Library` declares the bounded contexts of the crate.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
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

pub mod Assembly;

#[macro_use]
pub mod Lexeme;

pub mod Adapter;

pub mod Boundary;

pub mod Build;

/// Live Console over the Knowledge store.
pub mod Code;

pub mod Uses;

pub mod Console;

pub mod CLI;

pub mod Container;

pub mod Census;

pub mod Gate;

pub mod Codegen;

pub mod Configuration;

pub mod Debug;

pub mod Derive;

pub mod Documentation;

pub mod Format;

/// The build-identity context, loaded by an explicit path so the build script
/// can compile the same files by `#[path]` without a second copy.
#[path = "Identity/Context.rs"]
pub mod Identity;

pub mod Integration;

pub mod Inventory;

pub mod Knowledge;

pub mod Manifest;

pub mod Mine;

pub mod Oracle;

pub mod Plan;

pub mod Policy;

#[cfg(feature = "Query")]
pub mod Query;

pub mod Receipt;

pub mod Reconcile;

pub mod Release;

pub mod Repository;

pub mod Resolve;

pub mod Run;

pub mod Runtime;

pub mod Script;

pub mod Template;

pub mod TypeCheck;

pub mod Test;

pub mod Transfer;

pub mod Update;

pub mod Verify;

pub mod Viewer;
