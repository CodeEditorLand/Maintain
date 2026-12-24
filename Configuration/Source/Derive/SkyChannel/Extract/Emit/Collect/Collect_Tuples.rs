//! # Derive::SkyChannel::Extract::Emit::Collect::Collect_Tuples: The module-level tuple-returning function bindings.
//!
//! ## Contract
//!
//! - `Fn`: the module-level functions in one parsed file whose last expression
//!   resolves to a `sky://` target, mapped to that target.
//!
//! ## Limits
//!
//! - One leaf of `Derive::SkyChannel::Extract::Emit::Collect`; the parent
//!   module owns the shared contract.

use bbtree::unsync::BBTreeMap;

use crate::Derive::Channel::Project::Event;
use crate::Derive::SkyChannel::Extract::Emit::Resolve::Resolve_Expression::Fn as Resolve_Expression;
use crate::Derive::SkyChannel::Extract::Emit::Target::Enum as Target;

/// The module-level functions in one parsed file whose last expression resolves
/// to a `sky://` target, mapped to that target.
///
/// A tuple-returning helper (`fn AlreadyOpenEvent(uri) -> (&str, Value)`)
/// names the channel in its returned tuple, so a call to it resolves to the
/// first element; a `let (Channel, Payload) = Helper(...)` binding then
/// carries that target into `LogSkyEmit`. A helper returning
/// `Option<(&str, Value)>` with `Some((Const, ...))` match arms
/// (`Webview::Event_Of`) resolves the same way, including through `?`.
pub(crate) fn Fn(
	Source:&syn::File,

	Events:&[Event::Struct],

	Consts:&BBTreeMap<String, Target>,
) -> BBTreeMap<String, Target> {
	struct RawCollector {
		/// Every function name and its last expression, in source order.
		Raw:Vec<(String, syn::Expr)>,
	}

	impl<'ast> syn::visit::Visit<'ast> for RawCollector {
		/// Remember one function's name and the expression its block ends with.
		fn visit_item_fn(&mut self, Node:&'ast syn::ItemFn) {
			if let Some(syn::Stmt::Expr(Expression, _)) =
				Node.block.stmts.last()
			{
				self.Raw.push((Node.sig.ident.to_string(), Expression.clone()));
			}

			syn::visit::visit_item_fn(self, Node);
		}
	}

	let mut Raw = RawCollector { Raw:Vec::new() };

	syn::visit::Visit::visit_file(&mut Raw, Source);

	let mut Tuples:BBTreeMap<String, Target> = BBTreeMap::new();

	let NoScopes:Vec<BBTreeMap<String, Target>> = Vec::new();

	let NoTuples:BBTreeMap<String, Target> = BBTreeMap::new();

	for (Name, Expression) in &Raw.Raw {
		if let Some(Target) =
			Resolve_Expression(Expression, &NoScopes, Consts, &NoTuples, Events)
		{
			if Target.Sky() {
				Tuples.insert(Name.clone(), Target);
			}
		}
	}

	Tuples
}
