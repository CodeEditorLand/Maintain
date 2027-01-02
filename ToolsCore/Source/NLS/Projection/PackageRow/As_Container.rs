//! # ToolsCore::NLS::Projection::PackageRow::As_Container: wrap one PackageRow row as a Container row
//!
//! ## Contract
//!
//! - `As_Container`: the former `impl PackageRow` method verbatim.
//!
//! ## Limits
//!
//! - One leaf of `NLS::Projection::PackageRow`.

impl super::Struct::Struct {
	/// Wraps this PackageRow row as one canonical Container row.
	pub fn As_Container(&self) -> PackageRowContainer {
		PackageRowContainer::From_Body(
			format!("ToolsCorePackageRow:{}", self.Key),
			self.clone(),
		)
	}
}


use super::Type::Type as PackageRowContainer;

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
