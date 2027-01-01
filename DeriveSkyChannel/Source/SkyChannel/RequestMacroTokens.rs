//! # DeriveSkyChannel::SkyChannel::RequestMacroTokens: descend into a macro token stream for `RequestCollector`
//!
//! ## Contract
//!
//! - `Fn(Tokens, File, Events, Found)`: descend into the groups of a macro
//!   token stream for `RequestCollector`.

/// Descend into the groups of a macro token stream for `RequestCollector`.
pub fn Fn(
	Tokens: &proc_macro2::TokenStream,

	File: &str,

	Events: &[Event::ProjectEventRow],

	Found: &mut Vec<Emit::ProjectEmit>,
) {
	for Tree in Tokens.clone() {
		let Group = match Tree {
			proc_macro2::TokenTree::Group(Value) => Value,

			_ => continue,
		};

		let Stream = Group.stream();

		if super::RequestVisitGroup::Fn(&Stream, File, Events, Found) {
			continue;
		}

		super::RequestMacroTokens::Fn(&Stream, File, Events, Found);
	}
}

use ::DeriveChannel::Channel::Project::Event;

use crate::SkyChannel::Project::Emit;
