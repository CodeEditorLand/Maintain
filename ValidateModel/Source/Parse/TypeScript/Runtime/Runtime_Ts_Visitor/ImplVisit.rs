//! # ValidateModel::Parse::TypeScript::Runtime::Runtime_Ts_Visitor::ImplVisit: leaf

impl<'a> Visit<'a> for super::Struct {
	fn visit_import_declaration(&mut self, It: &ImportDeclaration<'a>) {
		let ID = match It.source.value.as_str().unwrap_or("") {
			"typescript" => Some("typescript import"),

			"@babel/parser" => Some("@babel/parser import"),

			"@swc/core" => Some("@swc/core import"),

			_ => None,
		};

		if let Some(ID) = ID {
			self.Hits.push(Runtime_Ts_Hit {
				ID: ID.to_string(),
				Index: It.span.start as usize,
			});
		}

		walk::walk_import_declaration(self, It);
	}

	fn visit_import_expression(&mut self, It: &ImportExpression<'a>) {
		if let Expression::StringLiteral(Text) = &It.source {
			if Text.value.as_str() == Some("typescript") {
				self.Hits.push(Runtime_Ts_Hit {
					ID: String::from("typescript dynamic import"),
					Index: It.span.start as usize,
				});
			}
		}

		walk::walk_import_expression(self, It);
	}

	fn visit_call_expression(&mut self, It: &CallExpression<'a>) {
		let First_String = match It.arguments.first() {
			Some(Argument::StringLiteral(Text)) => {
				Text.value.as_str().map(str::to_string)
			},

			_ => None,
		};

		let ID: Option<&str> = match &It.callee {
			Expression::Identifier(Ident) => {
				match Ident.name.as_str() {
					"require"
						if First_String.as_deref() == Some("typescript") =>
					{
						Some("typescript require")
					},

					"transpileModule" => Some("transpileModule"),

					"createLanguageService" => Some("createLanguageService"),

					_ => None,
				}
			},

			Expression::StaticMemberExpression(Member) => {
				match (&Member.object, Member.property.name.as_str()) {
					(
						Expression::Identifier(Object),
						"transpile" | "transpileModule",
					) if Object.name.as_str() == "ts" => Some("ts.transpile"),

					(Expression::Identifier(Object), "createSourceFile")
						if Object.name.as_str() == "ts" =>
					{
						Some("ts.createSourceFile")
					},

					(Expression::Identifier(Object), "createProgram")
						if Object.name.as_str() == "ts" =>
					{
						Some("ts.createProgram")
					},

					(
						Expression::Identifier(Object),
						"transform" | "transformSync",
					) if Object.name.as_str() == "esbuild" => Some("esbuild.transform"),

					_ => None,
				}
			},

			_ => None,
		};

		if let Some(ID) = ID {
			self.Hits.push(Runtime_Ts_Hit {
				ID: ID.to_string(),
				Index: It.span.start as usize,
			});
		}

		walk::walk_call_expression(self, It);
	}
}

use Syntactic::TypeScript::{
	Oxc::Ast::ast::{
		Argument,
		CallExpression,
		Expression,
		ImportDeclaration,
		ImportExpression,
		StaticMemberExpression,
	},
	Traverse::{Visit, walk},
};

use crate::Parse::TypeScript::Runtime::Runtime_Ts_Hit::Struct as Runtime_Ts_Hit;
