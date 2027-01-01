//! # ServiceGraph::ParseManageCalls: `.manage(expr)` provider expressions
//!
//! ## Contract
//!
//! - `Fn(Text) -> Vec<String>`: every `.manage(expr)` call argument, sliced
//!   from the `syn` AST span with whitespace collapsed to one space, in source
//!   order; nested calls and method chains are kept whole.
//! - `MUST` parse the Rust through `syn::parse_file`.
//!
//! ## Limits
//!
//! - Only the first argument is read; Tauri's `manage` takes one state value.
//! - Text that does not parse as Rust yields an empty list.

/// Parse `.manage(expr)` calls with balanced AST spans.
pub fn Fn(Text: &str) -> Vec<String> {

	let Ok(File) = syn::parse_file(Text) else {
		return Vec::new();
	};

	let mut Collector = Collector {
		Source: crate::RustSource::ServiceGraphRustSource::New(Text),

		Out: Vec::new(),
	};

	syn::visit::Visit::visit_file(&mut Collector, &File);

	Collector.Out
}

struct Collector<'a> {

	Source: crate::RustSource::ServiceGraphRustSource<'a>,

	Out: Vec<String>,
}

impl<'ast, 'a> syn::visit::Visit<'ast> for Collector<'a> {

	fn visit_expr_method_call(&mut self, Node: &'ast syn::ExprMethodCall) {
		if Node.method == "manage" {
			if let Some(First) = Node.args.first() {
				let Expression = self
					.Source
					.Slice(First.span())
					.split_whitespace()
					.collect::<Vec<_>>()
					.join(" ");

				self.Out.push(Expression);
			}
		}

		syn::visit::visit_expr_method_call(self, Node);
	}
}

use syn::spanned::Spanned;
