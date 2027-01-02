//! # ToolsCore::NLS::Projection::OutputFile::As_Container: wrap one OutputFile row as a Container row
//!
//! ## Contract
//!
//! - `As_Container`: the former `impl OutputFile` method verbatim.
//!
//! ## Limits
//!
//! - One leaf of `NLS::Projection::OutputFile`.

impl super::Struct::Struct {
	/// Wraps this OutputFile row as one canonical Container row.
	pub fn As_Container(&self) -> OutputFileContainer {
		OutputFileContainer::From_Body(
			format!("ToolsCoreOutputFile:{}", self.Path),
			self.clone(),
		)
	}
}


use super::Type::Type as OutputFileContainer;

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
