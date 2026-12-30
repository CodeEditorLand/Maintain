//! # Runtime: the shared process, pool and root runtime leaf of Maintain
//!
//! ## Contract
//!
//! - Declares the runtime surface every Maintain pass shares: `Command` (the
//!   process seam), `Pool` (the ordered and blocking executors), `Report` (the
//!   record vocabulary and printing helpers), `Root` (the Land root resolver),
//!   `Project` (the generated-file write), `Shell` (the POSIX shell and child
//!   `PATH` resolver), `Walk` (the directory walk) and `Host` (the portable
//!   host directory label).
//! - `MUST` keep every runtime module reachable from `Maintain` through the
//!   external crate path (`::Runtime::<Path>`); Maintain owns dispatch,
//!   registry rows, CLI verbs, gates and the build drivers.
//! - `MUST NOT` depend on `Maintain`; this crate sits below Maintain so a
//!   change to a Maintain generator, validator or driver never recompiles the
//!   runtime seam, and a change to one runtime module recompiles only this
//!   crate and its dependents.
//! - The one error enum and `Result::Type` live in the lower `Generator`
//!   crate's `Generator::Runtime::Error`; every runtime module imports them
//!   through `::Generator::Runtime::Error`.
//! - `Lexeme` registers the local `M!` lexeme name against the shared Factory
//!   lexicon; it owns no shape.
//!
//! ## Limits
//!
//! - Nothing at this level: crate root; each module owns its own contract.
//! - Does not own dispatch, registry rows, CLI verbs, gates or the build
//!   drivers; `Maintain` keeps those owners.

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

#[path = "Runtime/Command.rs"]
pub mod Command;

#[path = "Runtime/Host.rs"]
pub mod Host;

#[path = "Runtime/Pool.rs"]
pub mod Pool;

#[path = "Runtime/Project.rs"]
pub mod Project;

#[path = "Runtime/Report.rs"]
pub mod Report;

#[path = "Runtime/Root.rs"]
pub mod Root;

#[path = "Runtime/Shell.rs"]
pub mod Shell;

#[path = "Runtime/Walk.rs"]
pub mod Walk;
