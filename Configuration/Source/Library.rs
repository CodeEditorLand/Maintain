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

pub mod AssetTables;

pub mod CommandWire;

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

pub mod ContributionGraph;

pub mod Contract;

pub mod Debug;

pub mod DecisionPolicy;

pub mod Dependency;

pub mod Derive;

pub mod Derivation;

pub mod Documentation;

pub mod FeatureCore;

pub mod FeatureConformance;

pub mod FeatureMatrix;

pub mod Facts;

pub mod Fixture;

pub mod Format;

pub mod Icon;

pub mod Integration;

pub mod Inventory;

pub mod Knowledge;

pub mod KnowledgeDCE;

pub mod LanguageAssociations;

pub mod Manifest;

pub mod Manual;

pub mod Mine;

pub mod Oracle;

pub mod Ownership;

pub mod Plan;

pub mod Policy;

pub mod Provenance;

#[cfg(feature = "Query")]
pub mod Query;

pub mod Receipt;

pub mod Reconcile;

pub mod Regenerate;

pub mod Registry;

pub mod Release;

pub mod Render;

pub mod Repository;

pub mod Resolve;

pub mod Run;

pub mod Runtime;

pub mod Script;

pub mod Serve;

pub mod ServiceGraph;

pub mod Stage;

pub mod StateAuthority;

pub mod Template;

pub mod Tools;

pub mod TypeCheck;

pub mod Test;

pub mod Transfer;

pub mod Update;

pub mod Validate;

pub mod VerificationMatrix;

pub mod Verify;

pub mod Viewer;

pub mod Watch;
