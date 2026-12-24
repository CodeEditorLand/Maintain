//! # LibraryMaintain::Test::Identity::Capture: the record the real tree produces
//!
//! ## Contract
//!
//! - `Capture::Fn(<Inventory>, <Environment>)`: reads snapshot, configuration,
//!   dependency and revision for this package and returns the record with its
//!   evidence.
//! - `MUST` be stable across calls, report schema `Current`, product
//!   `Maintain`, version `0.0.1`, and lower-case 64-character digests.
//! - `MUST` report `Composition` as `Unresolved` and `Configuration` as
//!   `Partial` when nothing selects providers.
//! - `MUST NOT` watch an absent path or a Cargo-set variable as a Cargo
//!   directive, while still moving the key when a Cargo value changes.
//! - Refuses configuration when the caller cannot state a value or the
//!   inventory omits a name (mechanism: `Result` with `Error::Enum::Refused`);
//!   refuses a bad compiler lookup with `Error::Enum::Command`.
//!
//! ## Limits
//!
//! - Runs against this checkout, not a pinned commit, so revision digests are
//!   checked by shape rather than value.
//! - Does not assert every evidence field, only the snapshot, configuration and
//!   lock relationships.
//!
//! Test harness: the test functions share the `Environment`, `Package`,
//! `InventoryOf` and `Captured` fixtures.
//!
//! Because: a test process is not a build script, so the environment Cargo
//! would supply is stated by the test.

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

#[path = "Capture/Digest.rs"]
pub mod Digest;

#[path = "Capture/Product.rs"]
pub mod Product;

#[path = "Capture/Profile.rs"]
pub mod Profile;

#[path = "Capture/Snapshot.rs"]
pub mod Snapshot;

#[path = "Capture/Support.rs"]
pub mod Support;

#[path = "Capture/Values.rs"]
pub mod Values;
