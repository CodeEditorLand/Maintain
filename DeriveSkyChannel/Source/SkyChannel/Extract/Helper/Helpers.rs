//! # DeriveSkyChannel::SkyChannel::Extract::Helper::Helpers: Read every `...::<Module>::Fn` path reference in one Rust module.
//!
//! ## Contract
//!
//! - `Fn`: read every `...::<Module>::Fn` path reference in one Rust module.
//!
//! ## Limits
//!
//! - One leaf of `DeriveSkyChannel::SkyChannel::Extract::Helper`; the parent
//!   module owns the shared contract.

/// Read every `...::<Module>::Fn` path reference in one Rust module.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse.
pub fn Fn(Text: &str, Path: &str) -> Result<Vec<Helper>, Vec<String>> {
	if Legacy(Text) {
		return Ok(Vec::new());
	}

	let Source = M!(Take_Ok(syn::parse_file(Text), Each, Each, {
		return Err(vec![format!("{Path}: {Each}")]);
	}));

	struct HelperCollector<'a> {
		/// The repository-relative file the references were read from.
		File: &'a str,

		/// The path references found, in source order.
		Found: Vec<Helper>,
	}

	impl<'ast, 'a> syn::visit::Visit<'ast> for HelperCollector<'a> {
		/// Remember one path whose last segment is `Fn` and whose prefix names
		/// at least two module segments.
		fn visit_expr_path(&mut self, Node: &'ast syn::ExprPath) {
			let Segments: Vec<String> = Node
				.path
				.segments
				.iter()
				.map(|Each| Each.ident.to_string())
				.collect();

			if Segments.len() >= 3 && Segments[Segments.len() - 1] == "Fn" {
				let Path = Segments[..Segments.len() - 1].to_vec();

				if !self
					.Found
					.iter()
					.any(|Each| Each.File == self.File && Each.Path == Path)
				{
					self.Found.push(Helper {
						File: self.File.to_string(),

						Path,
					});
				}
			}

			syn::visit::visit_expr_path(self, Node);
		}

		/// Descend into an expression-position macro's token stream for Rust
		/// the syntax tree cannot see (`effect!(run_time, { ... })`).
		fn visit_expr_macro(&mut self, Node: &'ast syn::ExprMacro) {
			HelperMacroTokens(&Node.mac.tokens, self.File, &mut self.Found);

			syn::visit::visit_expr_macro(self, Node);
		}

		/// Descend into a statement-position macro's token stream.
		fn visit_stmt_macro(&mut self, Node: &'ast syn::StmtMacro) {
			HelperMacroTokens(&Node.mac.tokens, self.File, &mut self.Found);

			syn::visit::visit_stmt_macro(self, Node);
		}

		/// Descend into an item-position macro's token stream.
		fn visit_item_macro(&mut self, Node: &'ast syn::ItemMacro) {
			HelperMacroTokens(&Node.mac.tokens, self.File, &mut self.Found);

			syn::visit::visit_item_macro(self, Node);
		}
	}

	/// Descend into the groups of a macro token stream, visiting any group
	/// whose tokens parse as Rust statements or as a match-arm list.
	fn HelperMacroTokens(
		Tokens: &proc_macro2::TokenStream,

		File: &str,

		Found: &mut Vec<Helper>,
	) {
		for Tree in Tokens.clone() {
			let Group = match Tree {
				proc_macro2::TokenTree::Group(Value) => Value,

				_ => continue,
			};

			let Stream = Group.stream();

			if HelperVisitGroup(&Stream, File, Found) {
				continue;
			}

			HelperMacroTokens(&Stream, File, Found);
		}
	}

	/// Visit one macro group's tokens as a block or a match-arm list; whether
	/// it parsed.
	fn HelperVisitGroup(
		Stream: &proc_macro2::TokenStream,

		File: &str,

		Found: &mut Vec<Helper>,
	) -> bool {
		if let Ok(Block) =
			syn::parse2::<syn::Block>(quote::quote! { { #Stream } })
		{
			let mut Collector =
				HelperCollector { File, Found: std::mem::take(Found) };

			syn::visit::Visit::visit_block(&mut Collector, &Block);

			*Found = Collector.Found;

			return true;
		}

		if let Ok(Expression) =
			syn::parse2::<syn::Expr>(quote::quote! { match __Land { #Stream } })
		{
			let mut Collector =
				HelperCollector { File, Found: std::mem::take(Found) };

			syn::visit::Visit::visit_expr(&mut Collector, &Expression);

			*Found = Collector.Found;

			return true;
		}

		false
	}

	let mut Collector = HelperCollector { File: Path, Found: Vec::new() };

	syn::visit::Visit::visit_file(&mut Collector, &Source);

	Ok(Collector.Found)
}

use crate::SkyChannel::Extract::{
	Emit::Legacy::Fn as Legacy,
	Helper::Helper::HelperHelper as Helper,
};
