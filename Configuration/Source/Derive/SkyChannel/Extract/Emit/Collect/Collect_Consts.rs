//! # Derive::SkyChannel::Extract::Emit::Collect::Collect_Consts: The module-level `const` bindings that resolve to a `sky://` target.
//!
//! ## Contract
//!
//! - `Fn`: the module-level `const` bindings in one parsed file that resolve to
//!   a `sky://` target, resolved to a fixed point so one `const` may name
//!   another.
//!
//! ## Limits
//!
//! - One leaf of `Derive::SkyChannel::Extract::Emit::Collect`; the parent
//!   module owns the shared contract.

use bbtree::unsync::BBTreeMap;

use crate::Derive::Channel::Project::Event;
use crate::Derive::SkyChannel::Extract::Emit::Resolve::Resolve_Expression::Fn as Resolve_Expression;
use crate::Derive::SkyChannel::Extract::Emit::Target::Enum as Target;

/// The module-level `const` bindings in one parsed file that resolve to a
/// `sky://` target, resolved to a fixed point so one `const` may name another.
pub(crate) fn Fn(
	Source:&syn::File,

	Events:&[Event::Struct],
) -> BBTreeMap<String, Target> {
	struct RawCollector {
		/// Every `const` name and initializer, in source order.
		Raw:Vec<(String, syn::Expr)>,
	}

	impl<'ast> syn::visit::Visit<'ast> for RawCollector {
		/// Remember one `const` item's name and initializer.
		fn visit_item_const(&mut self, Node:&'ast syn::ItemConst) {
			self.Raw.push((Node.ident.to_string(), (*Node.expr).clone()));

			syn::visit::visit_item_const(self, Node);
		}
	}

	let mut Raw = RawCollector { Raw:Vec::new() };

	syn::visit::Visit::visit_file(&mut Raw, Source);

	let mut Consts:BBTreeMap<String, Target> = BBTreeMap::new();

	let NoScopes:Vec<BBTreeMap<String, Target>> = Vec::new();

	let NoTuples:BBTreeMap<String, Target> = BBTreeMap::new();

	for _ in 0..Raw.Raw.len() {
		let mut Progress = false;

		for (Name, Expression) in &Raw.Raw {
			if Consts.contains_key(Name) {
				continue;
			}

			if let Some(Target) = Resolve_Expression(
				Expression, &NoScopes, &Consts, &NoTuples, Events,
			) {
				if Target.Sky() {
					Consts.insert(Name.clone(), Target);

					Progress = true;
				}
			}
		}

		if !Progress {
			break;
		}
	}

	Consts
}
