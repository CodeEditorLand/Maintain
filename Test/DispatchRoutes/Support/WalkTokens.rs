//! # Test::DispatchRoutes::Support::WalkTokens: Descend macro token groups: parse a group as a block or as match arms and visit the AST; otherwise recurse into its nested groups.

use syn::{Expr, visit::Visit};

use crate::Support::Collector::Struct as Collector;
use crate::Support::Extracted::Struct as Extracted;
use crate::Support::LiteralTokens::Fn as LiteralTokens;

/// Descend macro token groups: parse a group as a block or as match arms and
/// visit the AST; otherwise recurse into its nested groups.
pub(crate) fn Fn(Tokens:&proc_macro2::TokenStream, Out:&mut Extracted) {
	for Tree in Tokens.clone() {
		let Group = match Tree {
			proc_macro2::TokenTree::Group(Value) => Value,

			_ => continue,
		};

		let Stream = Group.stream();

		if let Ok(Block) =
			syn::parse2::<syn::Block>(quote::quote! { { #Stream } })
		{
			let mut Visitor = Collector { Out:std::mem::take(Out) };

			Visitor.visit_block(&Block);

			*Out = Visitor.Out;

			continue;
		}

		if let Ok(Expression) =
			syn::parse2::<Expr>(quote::quote! { match __Land { #Stream } })
		{
			// Top-level arms of this group are the route arms; nested matches
			// inside an arm body are not routes, so their literals are not
			// collected.
			if let Expr::Match(Match) = &Expression {
				for Arm in &Match.arms {
					LiteralTokens(
						&quote::ToTokens::to_token_stream(&Arm.pat),
						&mut Out.Literals,
					);
				}
			}

			let mut Visitor = Collector { Out:std::mem::take(Out) };

			Visitor.visit_expr(&Expression);

			*Out = Visitor.Out;

			continue;
		}

		Fn(&Stream, Out);
	}
}
