//! # ValidateModel::Parse::Rust::Language::Language_Arms_Visitor::ImplVisit: leaf

impl<'ast> syn::visit::Visit<'ast> for super::Struct {
	fn visit_pat(&mut self, Node: &'ast syn::Pat) {
		match Node {
			syn::Pat::Lit(Literal) => {
				if let syn::Lit::Str(Text) = &Literal.lit {
					if let Some(Rest) = Text.value().strip_prefix("language:") {
						if self.Seen.insert(Rest.to_string()) {
							self.Arms.push(Rest.to_string());
						}
					}
				}
			},

			syn::Pat::Or(Or) => {
				for Case in &Or.cases {
					self.visit_pat(Case);
				}
			},

			syn::Pat::Paren(Paren) => {
				self.visit_pat(&Paren.pat);
			},

			_ => {},
		}
	}
}

use syn::visit::Visit as _;
