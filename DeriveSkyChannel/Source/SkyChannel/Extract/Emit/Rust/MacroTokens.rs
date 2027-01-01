//! # DeriveSkyChannel::SkyChannel::Extract::Emit::Rust::MacroTokens: Descend into the tokens of a macro invocation.
//!
//! ## Contract
//!
//! - `Fn`: descend into the tokens of a macro invocation, first visiting the
//!   whole stream as Rust statements, match arms or an expression list, then
//!   the groups whose tokens parse as one of those; the enclosing local
//!   `Scopes` stay visible to the visited expressions.
//!
//! ## Limits
//!
//! - One leaf of `DeriveSkyChannel::SkyChannel::Extract::Emit::Rust`; the parent module
//!   owns the shared contract.

/// Descend into the tokens of a macro invocation, visiting the whole stream
/// and then any group whose tokens parse as Rust statements, a match-arm list
/// or an expression list.
///
/// Macro DSLs carry real Rust expressions inside their tokens
/// (`Compositional::Trigger! { Rows: { "wire" => ... } }`,
/// `effect!(rt, { ... })`) and a syntax visitor cannot see inside a token
/// tree. A group that parses as a block is visited as a block; a group that
/// parses as a list of match arms is wrapped in a `match` and visited as an
/// expression; any other group is descended into token tree by token tree.
pub fn Fn(
	Tokens:&proc_macro2::TokenStream,

	File:&str,

	Events:&[Event::ProjectEventRow],

	Consts:&BBTreeMap<String, Target>,

	Tuples:&BBTreeMap<String, Target>,

	Suffixes:&[String],

	Scopes:&[BBTreeMap<String, Target>],

	Found:&mut Vec<Emit::ProjectEmit>,
) {

	// An expression macro (`assert_eq!`, `assert!`, ...) carries its arguments
	// directly in its token stream rather than inside a brace group; try the
	// whole stream first so an emit call nested in that list is read as the
	// expression it is.
	if Visit_Group(
		Tokens, File, Events, Consts, Tuples, Suffixes, Scopes, Found,
	) {
		return;
	}

	for Tree in Tokens.clone() {
		let Group = match Tree {
			proc_macro2::TokenTree::Group(Value) => Value,

			_ => continue,
		};

		let Stream = Group.stream();

		if Visit_Group(
			&Stream, File, Events, Consts, Tuples, Suffixes, Scopes, Found,
		) {
			continue;
		}

		Fn(&Stream, File, Events, Consts, Tuples, Suffixes, Scopes, Found);
	}
}

use bbtree::unsync::BBTreeMap;

use crate::{
	SkyChannel::{
		Extract::Emit::{
			Rust::Visit_Group::Fn as Visit_Group,
			Target::Enum as Target,
		},
		Project::Emit,
	},
};

use ::DeriveChannel::Channel::Project::Event;
