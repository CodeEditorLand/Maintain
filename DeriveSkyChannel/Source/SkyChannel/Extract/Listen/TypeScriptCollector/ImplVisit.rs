//! # DeriveSkyChannel::SkyChannel::Extract::Listen::TypeScriptCollector::ImplVisit: `oxc_ast_visit::Visit<'a> for TypeScriptCollector<'a>` implementation
//!
//! ## Contract
//!
//! - `impl `oxc_ast_visit::Visit<'a> for TypeScriptCollector<'a>``: records the
//!   `listen`/`Register` calls and `SkyEvent.<Variant>` references.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveSkyChannel::SkyChannel::Extract::Listen::TypeScriptCollector`; the
//!   parent module owns the shared contract.

impl<'a> Syntactic::TypeScript::Traverse::Visit<'a>
	for ListenTypeScriptCollector<'a>
{
	/// Record a `listen`/`Register` call with a `sky://` string literal.
	fn visit_call_expression(
		&mut self,

		Node: &Syntactic::TypeScript::Oxc::Ast::ast::CallExpression<'a>,
	) {
		if let Some(Name) = CallName(&Node.callee) {
			if Name == "listen" || Name == "Register" {
				if let Some(Wire) = FirstArgument(&Node.arguments) {
					if Wire.starts_with("sky://") {
						self.Found.push(Listen::ProjectListen {
							File: self.File.to_string(),

							Name: Wire,
						});
					}
				}
			}
		}

		Syntactic::TypeScript::Traverse::walk::walk_call_expression(self, Node);
	}

	/// Record a `SkyEvent.<Variant>` member resolved through the table.
	fn visit_static_member_expression(
		&mut self,

		Node: &Syntactic::TypeScript::Oxc::Ast::ast::StaticMemberExpression<'a>,
	) {
		if let Syntactic::TypeScript::Oxc::Ast::ast::Expression::Identifier(
			Object,
		) = &Node.object
		{
			if Object.name.as_str() == "SkyEvent" {
				if let Some(Each) = self
					.Events
					.iter()
					.find(|Each| Each.Variant == Node.property.name.as_str())
				{
					self.Found.push(Listen::ProjectListen {
						File: self.File.to_string(),

						Name: Each.Wire.clone(),
					});
				}
			}
		}

		Syntactic::TypeScript::Traverse::walk::walk_static_member_expression(
			self, Node,
		);
	}
}

use crate::SkyChannel::{
	Extract::Listen::{
		CallName::Fn as CallName,
		FirstArgument::Fn as FirstArgument,
		TypeScriptCollector::ListenTypeScriptCollector,
	},
	Project::Listen,
};
