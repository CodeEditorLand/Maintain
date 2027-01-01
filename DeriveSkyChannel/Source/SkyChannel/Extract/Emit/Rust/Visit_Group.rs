//! # DeriveSkyChannel::SkyChannel::Extract::Emit::Rust::Visit_Group: Visit one group's tokens as a block, a match-arm list or an expression list.
//!
//! ## Contract
//!
//! - `Fn`: visit one group's tokens as a block, a match-arm list or an
//!   expression list; whether it parsed. The enclosing local `Scopes` stay
//!   visible to the visited expressions.
//!
//! ## Limits
//!
//! - One leaf of `DeriveSkyChannel::SkyChannel::Extract::Emit::Rust`; the
//!   parent module owns the shared contract.

/// Visit one group's tokens as a block, a match-arm list or an expression
/// list; whether it parsed.
pub fn Fn(
	Stream: &proc_macro2::TokenStream,

	File: &str,

	Events: &[Event::ProjectEventRow],

	Consts: &BBTreeMap<String, Target>,

	Tuples: &BBTreeMap<String, Target>,

	Suffixes: &[String],

	Scopes: &[BBTreeMap<String, Target>],

	Found: &mut Vec<Emit::ProjectEmit>,
) -> bool {
	if let Ok(Block) = syn::parse2::<syn::Block>(quote::quote! { { #Stream } })
	{
		let mut Collector = RustCollector {
			File: File.to_string(),

			Found: std::mem::take(Found),

			Events,

			Consts,

			Tuples,

			Suffixes,

			Scopes: Scopes.to_vec(),
		};

		syn::visit::Visit::visit_block(&mut Collector, &Block);

		*Found = Collector.Found;

		return true;
	}

	if let Ok(Expression) =
		syn::parse2::<syn::Expr>(quote::quote! { match __Land { #Stream } })
	{
		let mut Collector = RustCollector {
			File: File.to_string(),

			Found: std::mem::take(Found),

			Events,

			Consts,

			Tuples,

			Suffixes,

			Scopes: Scopes.to_vec(),
		};

		syn::visit::Visit::visit_expr(&mut Collector, &Expression);

		*Found = Collector.Found;

		return true;
	}

	// `assert_eq!(EmitMeasured(Channel, ...), Err(...))` and the other
	// expression macros carry a comma-separated argument list directly in
	// their token stream. A parenthesized tuple expression parses any such
	// list (including a single expression) without guessing the macro grammar,
	// so a nested emit call is visited as the expression it is.
	if let Ok(Expression) =
		syn::parse2::<syn::Expr>(quote::quote! { ( #Stream ) })
	{
		let mut Collector = RustCollector {
			File: File.to_string(),

			Found: std::mem::take(Found),

			Events,

			Consts,

			Tuples,

			Suffixes,

			Scopes: Scopes.to_vec(),
		};

		syn::visit::Visit::visit_expr(&mut Collector, &Expression);

		*Found = Collector.Found;

		return true;
	}

	false
}

use bbtree::unsync::BBTreeMap;
use ::DeriveChannel::Channel::Project::Event;

use crate::SkyChannel::{
	Extract::Emit::{
		Rust::RustCollector::RustRustCollector as RustCollector,
		Target::Enum as Target,
	},
	Project::Emit,
};
