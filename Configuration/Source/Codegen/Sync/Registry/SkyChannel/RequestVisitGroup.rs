//! # Codegen::Sync::Registry::SkyChannel::RequestVisitGroup: visit one macro group's tokens as a block or match-arm list
//!
//! ## Contract
//!
//! - `Fn(Stream, File, Events, Found) -> bool`: visit one macro group's tokens
//!   as a block or a match-arm list; whether it parsed.

/// Visit one macro group's tokens as a block or a match-arm list; whether it
/// parsed.
pub fn Fn(
	Stream:&proc_macro2::TokenStream,

	File:&str,

	Events:&[Event::Struct],

	Found:&mut Vec<Emit::Struct>,
) -> bool {
	if let Ok(Block) = syn::parse2::<syn::Block>(quote::quote! { { #Stream } })
	{
		let mut Collector = RequestCollector {
			File:File.to_string(),

			Found:std::mem::take(Found),

			Events,

			Scopes:Vec::new(),
		};

		syn::visit::Visit::visit_block(&mut Collector, &Block);

		*Found = Collector.Found;

		return true;
	}

	if let Ok(Expression) =
		syn::parse2::<syn::Expr>(quote::quote! { match __Land { #Stream } })
	{
		let mut Collector = RequestCollector {
			File:File.to_string(),

			Found:std::mem::take(Found),

			Events,

			Scopes:Vec::new(),
		};

		syn::visit::Visit::visit_expr(&mut Collector, &Expression);

		*Found = Collector.Found;

		return true;
	}

	false
}

use crate::Derive::Channel::Project::Event;
use crate::Derive::SkyChannel::Project::Emit;

use super::RequestCollector::Struct::Struct as RequestCollector;
