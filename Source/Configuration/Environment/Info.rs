
//! # Configuration::Environment::Info: one declared variable
//!
//! ## What this is
//!
//! The type of a variable, its description, the values it accepts, its
//! default, the configuration path that sets it, and whether it is
//! sensitive.
//!
//! ## Why it exists
//!
//! A build reads dozens of variables, and a maintainer needs to know what
//! each one accepts without reading the code that consumes it.
//!
//! ## What it refuses
//!
//! - A value: this describes the variable, it never carries the secret.
//! - A derived key: `type` is pinned because it is a Rust keyword and the
//!   file's spelling.
//! - An untyped default: the default is a string the reader parses.

use serde::Deserialize;

/// One declared environment variable.
#[derive(Debug, Deserialize, Clone)]
pub struct Struct {
	/// The type the variable is read as.
	#[serde(rename = "type")]
	pub VarType:Option<String>,

	/// The prose that describes the variable.
	#[serde(rename = "description")]
	pub Description:Option<String>,

	/// The values the variable accepts.
	#[serde(rename = "values")]
	pub Values:Option<Vec<String>>,

	/// The value used when the variable is absent.
	#[serde(rename = "default")]
	pub Default:Option<String>,

	/// The configuration path that sets the variable.
	#[serde(rename = "config_path")]
	pub ConfigPath:Option<String>,

	/// Whether the variable carries a secret.
	#[serde(rename = "sensitive")]
	pub Sensitive:Option<bool>,
}
