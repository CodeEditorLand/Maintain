//! # ToolsCore::NLS::Projection::LocaleRow::As_Container: wrap one LocaleRow row as a Container row
//!
//! ## Contract
//!
//! - `As_Container`: the former `impl LocaleRow` method verbatim.
//!
//! ## Limits
//!
//! - One leaf of `NLS::Projection::LocaleRow`.

impl super::Struct::Struct {
	/// Wraps this LocaleRow row as one canonical Container row.
	pub fn As_Container(&self) -> LocaleRowContainer {
		LocaleRowContainer::From_Body(
			format!("ToolsCoreLocaleRow:{}", self.ID),
			self.clone(),
		)
	}
}


use super::Type::Type as LocaleRowContainer;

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
