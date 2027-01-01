//! # RunError: the ways a development run fails
//!
//! ## Contract
//!
//! - `RunErrorRunError`: closed set of failure variants, each naming the layer
//!   that failed.
//! - `IO` and `JSON` wrap `io::Error` and `serde_json::Error` via `#[from]` so
//!   the cause keeps its type.
//! - `Result::RunErrorResultType<T>` is `std::result::Result<T, Enum>`.
//!
//! ## Limits
//!
//! - Does not classify, retry or render a failure; callers own handling.
//! - A failure is a value; this type never panics or exits the process.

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

/// Every way a development run can fail.
#[derive(Debug, Error)]
pub enum RunErrorRunError {
	/// The configuration file is missing or unreadable.
	#[error("Configuration file not found or unreadable: {0}")]
	ConfigNotFound(PathBuf),

	/// The configuration could not be parsed.
	#[error("Failed to parse configuration: {0}")]
	ConfigParse(String),

	/// The named profile is not in the configuration.
	#[error("Profile '{0}' not found. Available profiles: {1}")]
	ProfileNotFound(String, String),

	/// The environment could not be resolved.
	#[error("Failed to resolve environment variables: {0}")]
	EnvironmentResolve(String),

	/// A required environment variable is absent.
	#[error("Required environment variable '{0}' is not set")]
	EnvironmentMissing(String),

	/// The file system refused an operation.
	#[error("File system error: {0}")]
	IO(#[from] io::Error),

	/// The configuration is not valid JSON.
	#[error("JSON parsing error: {0}")]
	JSON(#[from] serde_json::Error),

	/// The child process could not be started.
	#[error("Failed to start process: {0}")]
	ProcessStart(String),

	/// The child process exited non-zero.
	#[error("Process exited with code: {0}")]
	ProcessExit(i32),

	/// The child process was terminated by a signal.
	#[error("Process terminated by signal: {0}")]
	ProcessSignal(String),

	/// The live-reload port could not be bound.
	#[error("Failed to bind to port {0}: {1}")]
	PortBind(u16, String),

	/// The hot-reload setup failed.
	#[error("Hot-reload setup failed: {0}")]
	HotReload(String),

	/// The watch-mode setup failed.
	#[error("Watch mode setup failed: {0}")]
	WatchMode(String),

	/// The named dependency was not found.
	#[error("Dependency not found: {0}")]
	DependencyNotFound(String),

	/// An argument is not valid.
	#[error("Invalid argument: {0}")]
	InvalidArgument(String),

	/// The resolved run configuration is not valid.
	#[error("Invalid run configuration: {0}")]
	InvalidConfig(String),

	/// Two options contradict each other.
	#[error("Conflicting options: {0}")]
	ConflictingOptions(String),
}

pub mod Result {
	//! # RunError::Result: the alias every fallible run step returns
	//!
	//! ## Contract
	//!
	//! - `Type<T>`: alias for `std::result::Result<T,
	//!   RunError::RunErrorRunError>`.
	//!
	//! ## Limits
	//!
	//! - Nothing at this level: type alias; `RunError::RunErrorRunError` owns
	//!   every failure variant.

	/// The result every fallible run step returns.
	pub type RunErrorResultType<T> =
		std::result::Result<T, super::RunErrorRunError>;
}

use std::{io, path::PathBuf};

use thiserror::Error;
