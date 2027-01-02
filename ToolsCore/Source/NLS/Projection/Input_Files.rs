//! # ToolsCore::NLS::Projection::Input_Files: one public NLS projection leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `NLS::Projection::Input_Files` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::NLS::Projection` router; derived rows and bytes are unchanged.

/// Relative upstream input paths in deterministic order.
///
/// # Errors
///
/// Returns a labelled error when the upstream extensions root cannot be read.
pub fn Fn(Root: &Path) -> Result<Vec<String>, String> {
	let Base = Root.join(UPSTREAM_EXTENSIONS);

	let mut Files = vec![String::from(UPSTREAM_I18N)];

	for Directory in Read_Sorted_Directories(&Base)? {
		let Some(Extension) =
			Directory.file_name().and_then(|Each| Each.to_str())
		else {
			continue;
		};

		for File in Read_Sorted_Files(&Directory)? {
			let Some(Name) = File.file_name().and_then(|Each| Each.to_str())
			else {
				continue;
			};

			if Locale_Of_File(Name).is_some() {
				Files.push(format!("{UPSTREAM_EXTENSIONS}/{Extension}/{Name}"));
			}
		}
	}

	Ok(Files)
}


use super::Locale_Of_File::Fn as Locale_Of_File;
use super::Read_Sorted_Directories::Fn as Read_Sorted_Directories;
use super::Read_Sorted_Files::Fn as Read_Sorted_Files;
use super::Upstream_Extensions::Const as UPSTREAM_EXTENSIONS;
use super::Upstream_I18N::Const as UPSTREAM_I18N;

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
