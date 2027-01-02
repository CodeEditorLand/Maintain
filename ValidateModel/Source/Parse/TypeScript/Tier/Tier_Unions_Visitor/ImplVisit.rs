//! # ValidateModel::Parse::TypeScript::Tier::Tier_Unions_Visitor::ImplVisit: leaf

impl<'a> Visit<'a> for super::Struct {
	fn visit_ts_type_alias_declaration(
		&mut self,

		It: &TSTypeAliasDeclaration<'a>,
	) {
		if let Some(Middle) = It
			.id
			.name
			.as_str()
			.strip_prefix("Tier")
			.and_then(|Rest| Rest.strip_suffix("Value"))
		{
			if !Middle.is_empty() {
				let mut Values: BBTreeSet<String> = BBTreeSet::new();

				if let TSType::TSUnionType(Union) = &It.type_annotation {
					for Member in &Union.types {
						if let TSType::TSLiteralType(Literal) = Member {
							if let Syntactic::TypeScript::Oxc::Ast::ast::TSLiteral::StringLiteral(
								Text,
							) = &Literal.literal
							{
								Values.insert(
									Text.value
										.as_str()
										.unwrap_or("")
										.to_string(),
								);
							}
						}
					}
				}

				if !Values.is_empty() {
					self.Unions.insert(Middle.to_string(), Values);
				}
			}
		}

		walk::walk_ts_type_alias_declaration(self, It);
	}
}

use bbtree::unsync::{BBTreeSet};
use Syntactic::TypeScript::{
	Oxc::Ast::ast::{
		TSType,
		TSTypeAliasDeclaration,
	},
	Traverse::{Visit, walk},
};
