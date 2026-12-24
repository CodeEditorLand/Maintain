//! # Derive::SkyChannel::Extract::Emit::Rust::MacroTokens: Descend into the groups of a macro token stream.
//!
//! ## Contract
//!
//! - `Fn`: descend into the groups of a macro token stream, visiting any group
//!   whose tokens parse as Rust statements or as a match-arm list.
//!
//! ## Limits
//!
//! - One leaf of `Derive::SkyChannel::Extract::Emit::Rust`; the parent module
//!   owns the shared contract.

/// Descend into the groups of a macro token stream, visiting any group whose
/// tokens parse as Rust statements or as a match-arm list.
///
/// Macro DSLs carry real Rust expressions inside their tokens
/// (`Compositional::Trigger! { Rows: { "wire" => ... } }`,
/// `effect!(rt, { ... })`) and a syntax visitor cannot see inside a token
/// tree. A group that parses as a block is visited as a block; a group that
/// parses as a list of match arms is wrapped in a `match` and visited as an
/// expression; any other group is descended into token tree by token tree.
pub(crate) fn Fn(
	Tokens:&proc_macro2::TokenStream,

	File:&str,

	Events:&[Event::Struct],

	Consts:&BBTreeMap<String, Target>,

	Tuples:&BBTreeMap<String, Target>,

	Suffixes:&[String],

	Found:&mut Vec<Emit::Struct>,
) {
	for Tree in Tokens.clone() {
		let Group = match Tree {
			proc_macro2::TokenTree::Group(Value) => Value,

			_ => continue,
		};

		let Stream = Group.stream();

		if Visit_Group(&Stream, File, Events, Consts, Tuples, Suffixes, Found) {
			continue;
		}

		Fn(&Stream, File, Events, Consts, Tuples, Suffixes, Found);
	}
}

use bbtree::unsync::BBTreeMap;

use crate::Derive::Channel::Project::Event;
use crate::Derive::SkyChannel::Extract::Emit::Rust::Visit_Group::Fn as Visit_Group;
use crate::Derive::SkyChannel::Extract::Emit::Target::Enum as Target;
use crate::Derive::SkyChannel::Project::Emit;
