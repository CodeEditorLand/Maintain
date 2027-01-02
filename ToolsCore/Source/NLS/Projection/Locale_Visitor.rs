//! # ToolsCore::NLS::Projection::Locale_Visitor: the internal OXC AST locale visitor (struct + Visit impl)
//!
//! ## Contract
//!
//! - `Struct`: preserves the former `NLS::Projection::Locale_Visitor` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::NLS::Projection` router; derived rows and bytes are unchanged.

/// Internal OXC AST visitor state extracting the two upstream locale arrays
/// into typed rows; carries discovery flags. Not a domain row or Container
/// body.
pub(super) struct Struct {
	pub(super) Rows: Vec<LocaleRow>,

	pub(super) Found_Default: bool,

	pub(super) Found_Extra: bool,
}

impl<'a> Visit<'a> for Struct {
	fn visit_variable_declarator(&mut self, It: &VariableDeclarator<'a>) {
		let BindingPattern::BindingIdentifier(Identifier) = &It.id else {
			return;
		};

		let Is_Default = match Identifier.name.as_str() {
			"defaultLanguages" => true,

			"extraLanguages" => false,

			_ => return,
		};

		let Some(Expression::ArrayExpression(Array)) = &It.init else {
			return;
		};

		if Is_Default {
			self.Found_Default = true;
		} else {
			self.Found_Extra = true;
		}

		for Element in &Array.elements {
			let ArrayExpressionElement::ObjectExpression(Object) = Element
			else {
				continue;
			};

			let mut ID: Option<String> = None;

			let mut Folder: Option<String> = None;

			let mut Translation: Option<String> = None;

			for Property in &Object.properties {
				let ObjectPropertyKind::ObjectProperty(Property) = Property
				else {
					continue;
				};

				let Key = match &Property.key {
					PropertyKey::StaticIdentifier(Key) => Key.name.as_str(),

					PropertyKey::StaticStringLiteral(Key) => {
						Key.value.as_str().unwrap_or("")
					},

					_ => continue,
				};

				let Value = match &Property.value {
					Expression::StringLiteral(Value) => {
						Value.value.as_str().map(str::to_string)
					},

					_ => None,
				};

				match Key {
					"id" => ID = Value,

					"folderName" => Folder = Value,

					"translationId" => Translation = Value,

					_ => {},
				}
			}

			if let Some(ID) = ID {
				let Folder = Folder.unwrap_or_else(|| ID.clone());

				let Translation = Translation.unwrap_or_else(|| ID.clone());

				self.Rows.push(LocaleRow {
					ID,
					Folder,
					Translation,
					Default: Is_Default,
				});
			}
		}
	}
}


use super::LocaleRow::Struct as LocaleRow;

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
