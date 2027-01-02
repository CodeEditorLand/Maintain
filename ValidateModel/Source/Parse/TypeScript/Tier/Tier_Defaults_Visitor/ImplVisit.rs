//! # ValidateModel::Parse::TypeScript::Tier::Tier_Defaults_Visitor::ImplVisit: leaf

impl<'a> Visit<'a> for super::Struct {
	fn visit_object_property(&mut self, It: &ObjectProperty<'a>) {
		if let Expression::CallExpression(Call) = &It.value {
			if let Expression::Identifier(Callee) = &Call.callee {
				if Callee.name.as_str() == "Pick" {
					let Capability = match &It.key {
						PropertyKey::StaticIdentifier(Key) => {
							Some(Key.name.to_string())
						},

						PropertyKey::StaticStringLiteral(Key) => {
							Key.value.as_str().map(str::to_string)
						},

						_ => None,
					};

					let Key = match Call.arguments.first() {
						Some(Argument::StringLiteral(Text)) => {
							Text.value.as_str().map(str::to_string)
						},

						_ => None,
					};

					let Default = match Call.arguments.get(1) {
						Some(Argument::StringLiteral(Text)) => {
							Text.value.as_str().map(str::to_string)
						},

						_ => None,
					};

					if let (
						Some(Capability),
						Some(Key),
						Some(Default),
						Some(Type_Name),
					) = (
						Capability,
						Key,
						Default,
						Call.type_arguments
							.as_ref()
							.and_then(|Arguments| Arguments.params.first())
							.and_then(|Param| {
								match Param {
									TSType::TSTypeReference(Reference) => {
										match &Reference.type_name {
											TSTypeName::IdentifierReference(
												Ident,
											) => Some(Ident.name.to_string()),

											_ => None,
										}
									},

									_ => None,
								}
							})
							.and_then(|Name| {
								Name.strip_prefix("Tier")
									.and_then(|Rest| Rest.strip_suffix("Value"))
									.map(str::to_string)
							}),
					) {
						self.Defaults.insert(
							Capability,
							Tier_Pick { Default, Key, Type_Name },
						);
					}
				}
			}
		}

		walk::walk_object_property(self, It);
	}
}

use Syntactic::TypeScript::{
	Oxc::Ast::ast::{
		Argument,
		CallExpression,
		Expression,
		ObjectProperty,
		PropertyKey,
		TSType,
		TSTypeName,
	},
	Traverse::{Visit, walk},
};

use crate::Parse::TypeScript::Tier::Tier_Pick::Struct as Tier_Pick;
