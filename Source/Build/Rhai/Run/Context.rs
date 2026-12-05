
//! # Build::Rhai::Run::Context: what a script sees
//!
//! ## What this is
//!
//! The variables a profile's script reads: the profile name, the working
//! and manifest directories, the target triple, the workbench type, and the
//! profile's feature flags.
//!
//! ## Why it exists
//!
//! A script decides the build's environment from what the build already
//! knows, so the context is the seam between the configuration and the
//! script. One struct means a script reads a name that exists rather than
//! one that a caller happened to push into scope.
//!
//! ## What it refuses
//!
//! - A global: the values are pushed into a scope per run.
//! - A derived key: the field names are the scope names.
//! - A hidden default: an absent triple and workbench are `None`.

use std::collections::HashMap;

/// The values one profile's script reads.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The name of the profile being executed.
	pub ProfileName:String,

	/// The current working directory.
	pub Cwd:String,

	/// The manifest directory.
	pub ManifestDir:String,

	/// The target triple, for cross-compilation.
	pub TargetTriple:Option<String>,

	/// The workbench type of this profile.
	pub WorkbenchType:Option<String>,

	/// The feature flags of this profile.
	pub Features:HashMap<String, bool>,
}
