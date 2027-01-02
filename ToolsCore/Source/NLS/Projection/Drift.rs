//! # ToolsCore::NLS::Projection::Drift: one public NLS projection leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `NLS::Projection::Drift` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::NLS::Projection` router; derived rows and bytes are unchanged.

/// Compare every rendered projection with the committed file.
///
/// # Errors
///
/// Returns the derivation error when the upstream inputs cannot be read.
pub fn Fn(Root: &Path) -> Result<Vec<String>, String> {
	let Derived = Derive(Root)?;

	let mut Drift = Vec::new();

	for File in &Derived.Files {
		match Hosted::Scan::File::Text(&Root.join(&File.Path)) {
			Ok(Committed) => {
				if &*Committed != File.Text.as_str() {
					Drift.push(format!("stale: {}", File.Path));
				}
			},

			Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => {
				Drift.push(format!("missing: {}", File.Path));
			},

			Err(Cause) => {
				Drift.push(format!("unreadable: {}: {Cause}", File.Path));
			},
		}
	}

	Ok(Drift)
}


use super::Derive::Fn as Derive;

use std::path::{Path, PathBuf};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Syntactic::TypeScript::{
	Oxc::Ast::ast::{
		ArrayExpressionElement,
		BindingPattern,
		Expression,
		ObjectPropertyKind,
		PropertyKey,
		VariableDeclarator,
	},
	Traverse::Visit,
};
use Common::Localization::LocaleLabels::LOCALE_LABELS;
