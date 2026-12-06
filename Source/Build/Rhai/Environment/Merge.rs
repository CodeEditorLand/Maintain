//! # Build::Rhai::Environment::Merge: the four-layer merge
//!
//! ## What this is
//!
//! The simplified merge: templates, then the profile, then the script, over
//! the current environment when it was asked for.
//!
//! ## Why it exists
//!
//! Most callers know only these four layers. Naming the shortcut once means
//! a caller cannot pass an empty workbench or feature map in the wrong slot
//! and silently reorder the layers.
//!
//! ## What it refuses
//!
//! - A second order: the layers come from `Environment::Fn`.
//! - A hidden layer: the two it omits are stated empty.

use std::collections::HashMap;

/// Merge templates, the profile, the script, and the process environment.
pub fn Fn(
	TemplateEnvironment:HashMap<String, String>,

	ProfileEnvironment:HashMap<String, String>,

	ScriptEnvironment:HashMap<String, String>,

	PreserveCurrent:bool,
) -> HashMap<String, String> {
	crate::Build::Rhai::Environment::Fn(
		TemplateEnvironment,
		ProfileEnvironment,
		HashMap::new(),
		HashMap::new(),
		ScriptEnvironment,
		PreserveCurrent,
	)
}
