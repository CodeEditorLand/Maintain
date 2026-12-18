//! # Maintain: the Land maintenance library
//!
//! ## What this is
//!
//! `Maintain` is the one Rust entry point for Land maintenance: the policy,
//! the repositories, the manifests, the dependency update, format, codegen,
//! script, release, integration, inventory, test, transfer, debug, build,
//! run and eliminate passes. This file is the crate root; it declares the
//! bounded contexts and nothing else.
//!
//! ## Why it exists
//!
//! Every context is reached by one canonical path, so a caller names the
//! leaf (`Policy::Load::Fn`) instead of importing a facade. The root holds
//! only declarations, which keeps the module graph readable as the address
//! grammar this tree implements.
//!
//! ## What it refuses
//!
//! - A re-export: nothing is re-exported at any visibility, so the path stays
//!   the name.
//! - A definition: the root is a schema index, and a definition here would have
//!   no address.
//! - Lowercase identifiers: the house style is PascalCase on every surface,
//!   which is why the crate-wide allows above exist.
//!
//! Schema index: `Library` declares the bounded contexts of the crate.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match,
	// House style: a decision is a `match` with named arms, never an
	// `if let`, `matches!` or `?` shortcut. These lints contradict that
	// rule, so they are off crate-wide rather than per site.
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark
)]

pub mod Assembly;

#[macro_use]
pub mod Lexeme;

pub mod Adapter;

pub mod Build;

/// Live Console over the Knowledge store.
pub mod Code;

pub mod Uses;

pub mod Console;

pub mod CLI;

pub mod Census;

pub mod Gate;

pub mod Codegen;

pub mod Configuration;

pub mod Debug;

pub mod Derive;

pub mod Documentation;

pub mod Eliminate;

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

pub mod Test;

pub mod Transfer;

pub mod Update;

pub mod Verify;

pub mod Viewer;
