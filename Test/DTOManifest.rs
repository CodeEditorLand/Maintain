//! # Test::DTOManifest: the DTO manifests cover the Common shapes and every Mountain serde derive
//!
//! ## Contract
//!
//! - `FamilyManifestIsWellFormed`: `DeriveDTO::DTO::Manifest::Family::Const`
//!   builds a manifest with `Schema == 1`, declares unique family names, a
//!   source file that exists, non-empty unique `Structs`, and non-empty
//!   `Sky`/`Mountain` output paths.
//! - `MappedCommonTargetsExist`: every `Mapped.Common` target has the
//!   `Family::DTO::Struct` shape, names a declared family, and the family
//!   declares that struct.
//! - `ClassificationManifestCoversEverySerdeSite`: every serde derive site
//!   under `Element/Mountain/Configuration/Source/**/*.rs` appears exactly once
//!   across the typed `Mapped`, `Pending` and `Allow` tables; no table entry is
//!   stale or duplicated; `Pending` entries carry non-empty `Missing` and
//!   `Owner`; `Allow` entries carry a non-empty `Reason`.
//! - `MUST NOT` accept a missing site, a duplicate site or a stale manifest
//!   entry (mechanism: `(Path, Struct)` set comparison against the scan).
//!
//! ## Limits
//!
//! - The scan reads `#[derive(...)]` attributes that name `Serialize` or
//!   `Deserialize` directly (including `serde::Serialize`); it does not
//!   evaluate macros or `cfg_attr`.
//! - Compares source sites only; `CodegenDTO::Generator::DTO` output freshness
//!   is checked by `Gate::Check::State::DTO::DTO_Parity::Fn`.
//!
//! Because: the typed classification tables are the migration ledger; a serde
//! derive with no bucket would silently escape the DTO migration.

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

#[path = "DTOManifest/Manifest.rs"]
pub mod Manifest;

#[path = "DTOManifest/Support.rs"]
pub mod Support;
