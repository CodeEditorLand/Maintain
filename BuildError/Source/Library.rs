//! # BuildError: every way a build fails
//!
//! Classification (Container/Carrier/Ontology): closed error taxonomy - a typed
//! Atom enum with no Container identity/status/provenance.
//!
//! ## Contract
//!
//! - `BuildError`: closed `thiserror` enum of build failures: disk I/O, TOML
//!   edit and parse, JSON and JSON5 parse, missing directory, failed command,
//!   absent command, absent configuration file, existing backup, UTF-8
//!   conversion, plist parse, missing environment variable, missing Node
//!   sidecar and unsupported target.
//! - `MUST` each variant name the layer that failed and keep its source error
//!   where one exists.
//! - `Shell` carries the owned `Shell_Exit` (`Code(i32)` for a non-zero exit,
//!   `Signal` when the child died without an exit code) and renders
//!   `Command Failed: exit status: <code>` or `Command Failed: signal`; it
//!   never stores the platform `std::process::ExitStatus`.
//! - Converts each underlying library error once through `#[from]` (mechanism:
//!   `thiserror` derive).
//!
//! ## Limits
//!
//! - Does not classify, retry or recover failures; the orchestration and guard
//!   decide handling.
//! - Does not carry the step that failed beyond the variant's payload.
//! - A signalled child carries no signal number: `Shell_Exit::Signal` records
//!   only that the child died without an exit code.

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

/// Every way a build transaction can fail.
#[derive(Error, Debug)]
pub enum BuildError {
	/// An operating-system error.
	#[error("IO: {0}")]
	IO(#[from] io::Error),

	/// A TOML document could not be edited.
	#[error("TOML Editing: {0}")]
	Edit(#[from] toml_edit::TomlError),

	/// A TOML file could not be deserialised.
	#[error("TOML Parsing: {0}")]
	Parse(#[from] toml::de::Error),

	/// A JSON file could not be parsed or written.
	#[error("JSON: {0}")]
	JSON(#[from] serde_json::Error),

	/// A JSON5 file could not be parsed.
	#[error("JSON5: {0}")]
	JSONFive(#[from] json5::Error),

	/// A required directory is absent.
	#[error("Missing Directory: {0}")]
	Missing(PathBuf),

	/// The build command exited non-zero.
	#[error("Command Failed: {0}")]
	Shell(Shell_Exit),

	/// No build command was given.
	#[error("No Command Provided")]
	NoCommand,

	/// Neither Tauri configuration file is present.
	#[error("Tauri Configuration File Not Found")]
	Config,

	/// A backup file already occupies the guard's path.
	#[error("Backup File Exists: {0}")]
	Exists(PathBuf),

	/// A byte sequence was not valid UTF-8.
	#[error("UTF-8 Conversion: {0}")]
	UTF(#[from] std::string::FromUtf8Error),

	/// A plist could not be parsed or written.
	#[error("Plist: {0}")]
	Plist(#[from] plist::Error),

	/// A required environment variable is absent.
	#[error("Environment Variable Missing: {0}")]
	Environment(String),

	/// The Node sidecar a build requested is not provisioned for this host.
	#[error("Node Sidecar: {0}")]
	Sidecar(String),

	/// The target triple cannot be determined for this platform.
	#[error("Unsupported Target: {0}")]
	Target(String),
}

/// Owned settlement of the build command behind `BuildError::Shell`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shell_Exit {
	/// The command exited with this non-zero code.
	Code(i32),

	/// The command died without an exit code (by signal on Unix).
	Signal,
}

impl std::fmt::Display for Shell_Exit {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::Code(Code) => write!(Formatter, "exit status: {Code}"),

			Self::Signal => write!(Formatter, "signal"),
		}
	}
}

#[cfg(test)]
mod Test {
	use super::{BuildError, Shell_Exit};

	#[test]
	fn Shell_Exit_Renders_Exit_Status_And_Signal_Wording() {
		assert_eq!(
			BuildError::Shell(Shell_Exit::Code(7)).to_string(),
			"Command Failed: exit status: 7"
		);

		assert_eq!(
			BuildError::Shell(Shell_Exit::Signal).to_string(),
			"Command Failed: signal"
		);
	}
}

use std::{io, path::PathBuf};

use thiserror::Error;
