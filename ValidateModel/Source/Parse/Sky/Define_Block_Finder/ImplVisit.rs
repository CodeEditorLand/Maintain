//! # ValidateModel::Parse::Sky::Define_Block_Finder::ImplVisit: leaf

impl<'a> Visit<'a> for super::Struct {
	fn visit_object_property(&mut self, It: &ObjectProperty<'a>) {
		if matches!(&It.key, PropertyKey::StaticIdentifier(Key) if Key.name.as_str() == "define")
		{
			if let Expression::ObjectExpression(Object) = &It.value {
				if self.Flags.is_none() {
					let mut Inner = Define_Block_Visitor {
						Flags: Sky_Define_Flags::default(),
					};

					Inner.visit_object_expression(Object);

					self.Flags = Some(Inner.Flags);
				}
			}
		}

		walk::walk_object_property(self, It);
	}
}

use Syntactic::TypeScript::{
	Oxc::Ast::ast::{
		Expression,
		ObjectExpression,
		ObjectProperty,
		PropertyKey,
	},
	Traverse::{Visit, walk},
};

use crate::Parse::Sky::Sky_Define_Flags::Struct as Sky_Define_Flags;
use crate::Parse::Sky::Define_Block_Visitor::Struct as Define_Block_Visitor;
