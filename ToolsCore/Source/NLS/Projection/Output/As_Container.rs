//! # ToolsCore::NLS::Projection::Output::As_Container: wrap one Output row as a Container row
//!
//! ## Contract
//!
//! - `As_Container`: the former `impl Output` method verbatim.
//!
//! ## Limits
//!
//! - One leaf of `NLS::Projection::Output`.

impl super::Struct::Struct {
	/// Wraps this Output row as one canonical Container row.
	pub fn As_Container(&self) -> OutputContainer {
		OutputContainer::From_Body(
			format!("ToolsCoreOutput:{}", self.Digest),
			self.clone(),
		)
	}
}


use super::Type::Type as OutputContainer;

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
