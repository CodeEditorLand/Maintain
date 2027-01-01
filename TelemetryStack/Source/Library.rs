//! # TelemetryStack: the optional development telemetry stack
//!
//! ## Contract
//!
//! - `Run::Fn(&Path, Verb::TelemetryStackVerbEnum) -> Type<()>`: brings the
//!   Jaeger telemetry compose stack up or down, or the Console collector stack
//!   up or down.
//! - `MUST` degrade gracefully when docker, a compose implementation or the
//!   compose file is absent: warn and return `Ok(())`.
//! - `MUST` never shell out: every docker invocation goes through
//!   `Runtime::Command::Run::Fn` with an argument list.
//!
//! ## Limits
//!
//! - Does not install docker or pull images.
//! - Does not start the ConsoleViewer image; `Maintain Console --Run` owns
//!   that.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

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

pub mod Run;

pub mod Verb;
