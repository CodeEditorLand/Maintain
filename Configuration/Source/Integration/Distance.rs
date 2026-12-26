//! # Integration::Distance: ahead/behind distance to the upstream
//!
//! ## Contract
//!
//! - `Fn(Handle, Branch, Upstream) -> (usize, usize)`: how far a local branch
//!   is ahead of and behind its upstream.
//!
//! ## Limits
//!
//! - Collapses to `(0, 0)` when an upstream or revision cannot be resolved or
//!   `graph_ahead_behind` fails.

/// How far a local branch is ahead of and behind its upstream.
pub(in crate::Integration) fn Fn(
	Handle:&git2::Repository,

	Branch:&str,

	Upstream:Option<&str>,
) -> (usize, usize) {

	let Upstream = M!(Take_Some_Or(Upstream, Each, return (0, 0)));

	let Local = M!(Take_Some_Or(
		super::Target::Fn(Handle, Branch),

		Each,

		return (0, 0)
	));

	let Remote = M!(Take_Some_Or(
		super::Target::Fn(Handle, Upstream),

		Each,

		return (0, 0)
	));

	// The same commit is ahead by zero and behind by zero without walking
	// either graph, which is the common case for a tree that was just synced.
	match Local == Remote {
		true => return (0, 0),

		false => {},
	}

	match Handle.graph_ahead_behind(Local, Remote) {
		Ok((Ahead, Behind)) => (Ahead, Behind),

		Err(_) => (0, 0),
	}
}
