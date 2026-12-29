//! # LibraryMaintain::Test::Codegen::DTOGenerator: the DTO generator covers
//! the Common family manifest and the Mountain classification
//!
//! ## Contract
//!
//! - `FamilyManifestDerivesEveryDTO`: `Derive::DTO::Derive::Surface::Fn::Fn`
//!   resolves all 26 Common families and 207 declared DTO names to source
//!   items, and every family's Sky and Mountain output carries the `Maintain
//!   Codegen DTO` banner.
//! - `GeneratedOutputsAreFresh`: `Codegen::Generator::DTO::Fn::Fn(root, true)`
//!   reports no change, so the committed Sky `.d.ts` and Mountain `.rs` outputs
//!   equal a fresh render.
//! - `MappedAliasesAreEmitted`: every Mapped classification row appears as a
//!   `pub type <Struct> = Common::<Family>::DTO::<Path>;` alias in its family's
//!   Mountain output.
//! - `NoHandBuiltTypeScriptText`: `Codegen/DTO.rs` contains no
//!   `format!`/`.push_str`/`.replace`/`.find` splice patterns, uses typed
//!   `Section::Type`/`Section::Import` declarations, and is absent from the
//!   generation ledger's `SpliceAllow`.
//! - `MountainAliasesAreCompiled`: `Mountain`'s `Library.rs` declares the
//!   `Generated_DTO` tree with one `#[path]` module per family output.
//! - `MUST` fail on a missing family, an unresolved manifest name or a stale
//!   output (mechanism: assertions and `expect`).
//! - `Domain`: the `Derivation::DTO::Domain` renders the same 74 artifacts
//!   (52 Common DTO declarations/aliases plus the shared cross-language module,
//!   the compact codec runtime module, 17 contract-family modules, the
//!   compatibility barrel, the Rust module and the contract module index),
//!   stamps a canonical `Land.Certificate/1` equal to the engine certificate,
//!   round-trips `Encode`/`Decode`, reuses the memory memo and reports every
//!   committed output and the certificate fresh.
//!
//! ## Limits
//!
//! - Reads the committed tree and the manifests; it does not write or
//!   regenerate any file.
//! - The tsrs type-check runs in `Eliminated::Fn` while the derivation forms
//!   each artifact; this test asserts the dry-run answer.
//!
//! Because: the family manifest names the DTOs and the Mountain classification
//! names their aliases, so coverage is a join of both manifests against the
//! derived project and the committed outputs.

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

#[path = "DTOGenerator/Manifest.rs"]
pub mod Manifest;

#[path = "DTOGenerator/Domain.rs"]
pub mod Domain;

#[path = "DTOGenerator/Support.rs"]
pub mod Support;

#[path = "DTOGenerator/TypeScript.rs"]
pub mod TypeScript;
