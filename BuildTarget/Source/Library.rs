//! # BuildTarget: the platform a build targets
//!
//! Classification (Container/Carrier/Ontology): typed value-row table -
//! the one platform table is `Hosted::Platform::Target::{Row, Const, Find}`
//! and the SideCar Node layout/scanner is `Hosted::Platform::Node`; `Supported`,
//! `Current` and `Detect` are projections over the Hosted tables.
//!
//! ## Contract
//!
//! - Declares the children of the target platform: `Architecture`, `Current`,
//!   `Detect`, `Node` and `Supported`.
//! - `MUST` each target triple is stated once (owned by
//!   `Hosted::Platform::Target`) and keeps Tauri's spelling.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only schema index; the children own the
//!   platform table and detection.
//!
//! Schema index: `Target` declares the triple and the platform table.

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

pub mod Architecture;

pub mod Current;

pub mod Detect;

pub mod Node;

pub mod Supported;
