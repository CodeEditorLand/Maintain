
//! # Configuration::Workbench: the workbench settings
//!
//! ## What this is
//!
//! The default workbench type, the types the file declares available, and
//! the feature set of each one.
//!
//! ## Why it exists
//!
//! A profile names a workbench, and the workbench decides which features and
//! polyfills the build turns on. Keeping the declaration and the per-type
//! feature sets together means a build resolves both from one block.
//!
//! ## What it refuses
//!
//! - A workbench the file does not declare: validation reports it.
//! - A derived key: every field pins the shipped spelling.
//! - A second feature table: `Features` is the only one.

use std::collections::HashMap;

use serde::Deserialize;

pub mod Default;
pub mod Features;

/// The workbench settings of the configuration file.
#[derive(Debug, Deserialize, Clone)]
pub struct Struct {
	/// The workbench type used when a profile names none.
	#[serde(rename = "default")]
	pub Default:Option<String>,

	/// The workbench types the file declares.
	#[serde(rename = "available")]
	pub Available:Option<Vec<String>>,

	/// The feature set of each workbench type.
	#[serde(rename = "features")]
	pub Features:Option<HashMap<String, Features::Struct>>,
}
