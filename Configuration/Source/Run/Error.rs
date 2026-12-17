//! # Run::Error: the ways a development run fails
//!
//! ## What this is
//!
//! A closed enum of the ways a run fails: the configuration file, the
//! profile, the environment, the file system, the JSON, the child process,
//! the port, the hot-reload and watch setup, the dependency, and the
//! arguments.
//!
//! ## Why it exists
//!
//! One enum keeps the list closed, so a new failure adds a variant rather
//! than a string. `IO` and `JSON` carry the underlying error rather than its
//! rendering, so the cause stays inspectable.
//!
//! ## What it refuses
//!
//! - A panicking run: a failure is a value, never a process abort.
//! - A rendered cause: the two wrapped errors keep their type.
//! - A swallowed message: every variant names the layer that failed.

use std::{io, path::PathBuf};

use thiserror::Error;

/// Every way a development run can fail.
#[derive(Debug, Error)]
pub enum Enum {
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

	//! # Run::Error::Result: the alias every fallible run step returns
	//!
	//! ## What this is
	//!
	//! `Type<T>` is `std::result::Result<T, Run::Error::Enum>`.
	//!
	//! ## Why it exists
	//!
	//! A step's signature then names one error type and one spelling, so a
	//! caller reads `Type<()>` and knows which failure it will match.
	//!
	//! ## What it refuses
	//!
	//! - A second error parameter: the enum is fixed by the path.
	//! - A rendered cause: the enum carries the error.

	/// The result every fallible run step returns.
	pub type Type<T> = std::result::Result<T, super::Enum>;
}
