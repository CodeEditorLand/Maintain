//! # ValidateModel::Parse::Rust::Handler::Handler_Visitor::ImplVisit: leaf

impl<'ast> syn::visit::Visit<'ast> for super::Struct {
	fn visit_macro(&mut self, Node: &'ast syn::Macro) {
		if self.Found {
			return;
		}

		if Node
			.path
			.segments
			.last()
			.is_some_and(|Segment| Segment.ident == "generate_handler")
		{
			self.Found = true;

			self.Entries = Parse_Handler_Tokens(Node.tokens.clone());
		}
	}
}

use crate::Parse::Rust::Handler::Parse_Handler_Tokens::Fn as Parse_Handler_Tokens;
