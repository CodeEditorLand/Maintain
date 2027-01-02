//! # ValidateModel::Parse::Rust::Runtime::Runtime_Rust_Visitor::ImplVisit: leaf

impl<'ast> syn::visit::Visit<'ast> for super::Struct {
	fn visit_expr_call(&mut self, Node: &'ast syn::ExprCall) {
		if let syn::Expr::Path(Path) = &*Node.func {
			let Segments: Vec<String> = Path
				.path
				.segments
				.iter()
				.map(|Each| Each.ident.to_string())
				.collect();

			if Segments.len() >= 2
				&& Segments[0] == "Script"
				&& Segments[1] == "Bind"
			{
				self.Hits.push(Runtime_Rust_Hit {
					ID: String::from("Script::Bind call"),
					Line: Node.func.span().start().line,
				});
			}
		}

		syn::visit::visit_expr_call(self, Node);
	}

	fn visit_path(&mut self, Node: &'ast syn::Path) {
		if let Some(First) = Node.segments.first() {
			let Name = First.ident.to_string();

			let Shadowed = match Node.segments.len() {
				1 => self.Local.contains(&Name) || self.Values.contains(&Name),

				_ => self.Local.contains(&Name),
			};

			if Is_Parser_Crate_Name(&Name) && !Shadowed {
				self.Hits.push(Runtime_Rust_Hit {
					ID: String::from("Syntactic/Style/Eliminate/oxc/tsrs call"),
					Line: Node.span().start().line,
				});
			}

			if Node.segments.len() >= 2
				&& Name == "Rest"
				&& Node.segments[1].ident == "Transpile"
			{
				self.Hits.push(Runtime_Rust_Hit {
					ID: String::from("Rest::Transpile call"),
					Line: Node.span().start().line,
				});
			}
		}

		syn::visit::visit_path(self, Node);
	}

	fn visit_use_tree(&mut self, Node: &'ast syn::UseTree) {
		match Node {
			syn::UseTree::Path(Path) => {
				let Name = Path.ident.to_string();

				if Is_Parser_Crate_Name(&Name) && !self.Local.contains(&Name) {
					self.Hits.push(Runtime_Rust_Hit {
						ID: String::from(
							"Syntactic/Style/Eliminate/oxc/tsrs call",
						),
						Line: Path.ident.span().start().line,
					});
				}

				if Name == "Rest" {
					if let syn::UseTree::Path(Inner) = &*Path.tree {
						if Inner.ident == "Transpile" {
							self.Hits.push(Runtime_Rust_Hit {
								ID: String::from("Rest::Transpile call"),
								Line: Inner.ident.span().start().line,
							});
						}
					}
				}

				syn::visit::Visit::visit_use_tree(self, &Path.tree);
			},

			syn::UseTree::Group(Group) => {
				for Item in &Group.items {
					self.visit_use_tree(Item);
				}
			},

			_ => {},
		}
	}
}

use syn::spanned::Spanned as _;
use syn::visit::Visit as _;

use crate::Parse::Rust::Runtime::Runtime_Rust_Hit::Struct as Runtime_Rust_Hit;
use crate::Parse::Rust::Runtime::Is_Parser_Crate_Name::Fn as Is_Parser_Crate_Name;
