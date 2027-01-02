//! # GeneratorRegistry: the typed generation-registry data tables
//!
//! ## Contract
//!
//! - Holds the pure generation-registry data shared by Maintain's registry,
//!   ledger view, projection, validators and gates, and by the lower
//!   `Implementation` leaf crate: the `Schema`/`Generation_Schema` tags,
//!   `Owner`, `Ledger_Finding`, `Section`, `Ledger_Row`, `Generator`,
//!   `Derivation`, `Extra_Artifact`, `Input_Kind`/`Input_Declaration` with
//!   `Declare_File`/`Declare_Owner`/`Declare_Digest`, `CLI_Kind`/`CLI_Verb`,
//!   and the committed tables `Owners()`, `Findings()`, `Overlaps()`,
//!   `Emission_Exemptions()`, `Emission_Baselines()`, `Generators()`,
//!   `Derivations()`, `Other_Artifacts()`, `Find_Derivation()` and
//!   `CLI_Verbs()`. Generator and ledger rows carry `Renderers`, `Mechanism`
//!   and `Language` metadata; generator, artifact and derivation rows whose
//!   only renderer is their `Source` compute that slice from `Source`. The
//!   typed `Emission_Exemption` and `Emission_Baseline` tables are retired and
//!   empty after task-179 removed the stale manual-emission ratchet. A
//!   `Section::Generators` derivation row carries no authored ledger copy:
//!   `Derivations()` resolves its `Ledger` projection from the single
//!   `Generators()` row with the same id, so generator ledger data is authored
//!   once.
//!
//! ## Hierarchy
//!
//! One category per semantic family; leaves are nameless (`Struct`, `Enum`,
//! `Fn`, `Const`) and reached through path-qualified names:
//!
//! - `Owner`: `Struct`, `Owners::Fn`, `Validate::Fn`, `As_Container`, `Kind`, `Type`.
//! - `Ledger`: `Section::Enum`, `Schema::Const`, `Generation::Const`, `Ledger_Finding`
//!   (row), `Ledger_Row` (row, with `Empty::Const`), `Findings::Fn`, `Overlaps::Fn`.
//! - `Generator`: `Struct`, `Generators::Fn`, `Source_Renderers::Fn`, `Mechanism::Enum`,
//!   `Language::Enum`, `Generator_Source_Directories::Fn`, `Find_Generator_By_Verb::Fn`,
//!   `Validate::Fn`, `As_Container`, `Kind`, `Type`.
//! - `Derivation`: `Struct`, `Derivations::Fn`, `Derivation_Source_Directories::Fn`,
//!   `Find_Derivation::Fn`, `Validate::Fn`, `As_Container`, `Kind`, `Type`.
//! - `Artifact`: `Extra_Artifact` (row), `Other_Artifacts::Fn`.
//! - `Emission`: `Emission_Pattern::Enum`, `Emission_Kind::Enum`,
//!   `Emission_Exemption` (row), `Emission_Baseline` (row), `Emission_Exemptions::Fn`,
//!   `Emission_Baselines::Fn` (both empty after task-179).
//! - `Input`: `Input_Kind::Enum`, `Input_Declaration` (row), `Declare_File::Fn`,
//!   `Declare_Owner::Fn`, `Declare_Digest::Fn`, `Derived::{Gate_Inputs, Registry_Base, Profile_Base, From_Path, Push}`.
//! - `CLI`: `CLI_Kind::Enum`, `CLI_Verb` (row), `CLI_Verbs::Fn`.
//!
//! Each row module also owns `Kind` and `Type`; `As_Container` and `Validate` are
//! sibling leaves.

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

pub mod Artifact;

pub mod CLI;

pub mod Derivation;

pub mod Emission;

pub mod Generator;

pub mod Input;

pub mod Ledger;

pub mod Owner;
