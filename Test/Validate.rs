//! # Test::Validate: the Rust replacement for `Script/Validate/test/*.test.mjs`
//!
//! ## Contract
//!
//! - Extractor unit and property tests: `Strip_Comments` preserves byte length
//!   and newline count; `Mask_Strings` blanks literal contents; the
//!   `generate_handler!` token walk reads cfg-gated and unconditional commands;
//!   OXC extractors classify `import.meta.env` and `process.env` reads.
//! - Parser-backed extractor tests: generated descriptors parse with unique
//!   names, resolved bases and Route flags; the Rust/TS define tables agree
//!   row-for-row; the typed `Icon::Variant` resolver is exercised through its
//!   public enum instead of the retired source-text icon-key scanner.
//! - TOML tests: tables, dotted keys, inline tables and arrays parse; duplicate
//!   keys and malformed documents are refused; seeded random documents
//!   round-trip; repository manifests resolve their profile/pairing/alias rows
//!   and wiring invariants.
//! - Repository/report tests: `Diff_Sets`, `Sample`, `Line_At`, `Walk`,
//!   `Read_JSON`/`Write_JSON`, severity counts, strict-mode pass/fail and
//!   unknown `--Only` names.
//! - `MUST NOT` write to the repository: only the `Write_JSON` helper test
//!   writes, and only inside a temporary directory.
//!
//! ## Limits
//!
//! - Property generators are deterministic (Mulberry32) and seeded like the
//!   removed JavaScript tests; they are not a proof of parser equivalence.
//! - Current-tree validator runs belong to `Gate::Derivation`'s
//!   `ValidationHarnessCheck` (the whole `Validate::Registry::All` through
//!   `Validate::Run_Gated`); this target keeps the synthetic-fixture validator
//!   negatives and the parser/report unit tests.
//!
//! Test harness: `Support::Core` (`Root`, `Default_Options`, `Read`),
//! `Support::Generator` (seeded Mulberry32 generators), `Support::Fixture`
//! (scratch roots and fixture writers), `Support::Selection` (`Impact`,
//! `Names`), `Support::TOML` (`Escape_Basic`) and `Support::Incremental`
//! (`CACHE_INPUTS`, `CACHE_CONFIG`) hold the shared helpers; each leaf imports
//! them in its footer.
//!
//! The target is a router: `Lexical`, `Extractor`, `TOML`, `Repository`,
//! `Naming`, `Selection`, `Validator`, `Incremental`, `Impact` and `Support`
//! declare one module per leaf.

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

#[path = "Validate/Lexical.rs"]
pub mod Lexical;

#[path = "Validate/Extractor.rs"]
pub mod Extractor;

#[path = "Validate/TOML.rs"]
pub mod TOML;

#[path = "Validate/Repository.rs"]
pub mod Repository;

#[path = "Validate/Naming.rs"]
pub mod Naming;

#[path = "Validate/Selection.rs"]
pub mod Selection;

#[path = "Validate/Validator.rs"]
pub mod Validator;

#[path = "Validate/Incremental.rs"]
pub mod Incremental;

#[path = "Validate/Impact.rs"]
pub mod Impact;

#[path = "Validate/Support.rs"]
pub mod Support;
