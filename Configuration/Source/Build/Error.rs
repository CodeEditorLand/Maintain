//! # Build::Error: every way a build fails
//!
//! ## What this is
//!
//! A closed enum of the ways the build transaction fails: the disk, a TOML
//! edit or parse, a JSON or JSON5 parse, a missing directory, a failed
//! command, an absent command, an absent configuration file, an existing
//! backup, a UTF-8 conversion, a plist parse, and a missing environment
//! variable.
//!
//! ## Why it exists
//!
//! The guard restores a file on drop, so a failure must carry enough context
//! to say which step stopped. One enum keeps the list closed and lets the
//! `?` operator convert each underlying library error once.
//!
//! ## What it refuses
//!
//! - A string error: every variant names the layer that failed.
//! - A swallowed cause: each conversion keeps the source error.
//! - A panic as control flow: a failure is a value.

use std::{io, path::PathBuf};

use thiserror::Error;

/// Every way a build transaction can fail.
#[derive(Error, Debug)]
pub enum Enum {
	/// An operating-system error.
	#[error("IO: {0}")]
	IO(#[from] io::Error),

	/// A TOML document could not be edited.
	#[error("Toml Editing: {0}")]
	Edit(#[from] toml_edit::TomlError),

	/// A TOML file could not be deserialised.
	#[error("Toml Parsing: {0}")]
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
	Shell(std::process::ExitStatus),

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
	Utf(#[from] std::string::FromUtf8Error),

	/// A plist could not be parsed or written.
	#[error("Plist: {0}")]
	Plist(#[from] plist::Error),

	/// A required environment variable is absent.
	#[error("Environment Variable Missing: {0}")]
	Environment(String),

	/// The target triple cannot be determined for this platform.
	#[error("Unsupported Target: {0}")]
	Target(String),
}
