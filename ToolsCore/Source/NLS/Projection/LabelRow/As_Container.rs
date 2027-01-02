//! # ToolsCore::NLS::Projection::LabelRow::As_Container: wrap one LabelRow row as a Container row
//!
//! ## Contract
//!
//! - `As_Container`: the former `impl LabelRow` method verbatim.
//!
//! ## Limits
//!
//! - One leaf of `NLS::Projection::LabelRow`.

impl super::Struct::Struct {
	/// Wraps this LabelRow row as one canonical Container row.
	pub fn As_Container(&self) -> LabelRowContainer {
		LabelRowContainer::From_Body(
			format!("ToolsCoreLabelRow:{}", self.Label),
			self.clone(),
		)
	}
}


use super::Type::Type as LabelRowContainer;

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
