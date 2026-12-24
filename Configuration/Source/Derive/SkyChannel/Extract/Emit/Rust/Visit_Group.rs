//! # Derive::SkyChannel::Extract::Emit::Rust::Visit_Group: Visit one group's tokens as a block or a match-arm list.
//!
//! ## Contract
//!
//! - `Fn`: visit one group's tokens as a block or a match-arm list; whether it
//!   parsed.
//!
//! ## Limits
//!
//! - One leaf of `Derive::SkyChannel::Extract::Emit::Rust`; the parent module
//!   owns the shared contract.

/// Visit one group's tokens as a block or a match-arm list; whether it parsed.
pub(crate) fn Fn(
	Stream:&proc_macro2::TokenStream,

	File:&str,

	Events:&[Event::Struct],

	Consts:&BBTreeMap<String, Target>,

	Tuples:&BBTreeMap<String, Target>,

	Suffixes:&[String],

	Found:&mut Vec<Emit::Struct>,
) -> bool {
	if let Ok(Block) = syn::parse2::<syn::Block>(quote::quote! { { #Stream } })
	{
		let mut Collector = RustCollector {
			File:File.to_string(),

			Found:std::mem::take(Found),

			Events,

			Consts,

			Tuples,

			Suffixes,

			Scopes:Vec::new(),
		};

		syn::visit::Visit::visit_block(&mut Collector, &Block);

		*Found = Collector.Found;

		return true;
	}

	if let Ok(Expression) =
		syn::parse2::<syn::Expr>(quote::quote! { match __Land { #Stream } })
	{
		let mut Collector = RustCollector {
			File:File.to_string(),

			Found:std::mem::take(Found),

			Events,

			Consts,

			Tuples,

			Suffixes,

			Scopes:Vec::new(),
		};

		syn::visit::Visit::visit_expr(&mut Collector, &Expression);

		*Found = Collector.Found;

		return true;
	}

	false
}

use bbtree::unsync::BBTreeMap;

use crate::Derive::Channel::Project::Event;
use crate::Derive::SkyChannel::Extract::Emit::Rust::RustCollector::Struct as RustCollector;
use crate::Derive::SkyChannel::Extract::Emit::Target::Enum as Target;
use crate::Derive::SkyChannel::Project::Emit;
