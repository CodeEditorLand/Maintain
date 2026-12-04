//=============================================================================//
// File Path: Element/Maintain/Source/Function/Update/Ecosystem.rs
//=============================================================================//
// Module: Ecosystem
//
// Brief Description: Which ecosystem one run covers.
//
// WHY THIS EXISTS:
// ================
//
// `--ecosystem=cargo` is the flag a maintainer reaches for when only one
// half of the tree may move, and the answer it needs is one predicate asked
// in two places: while a plan is built, so a filtered run never runs a
// command it would discard, and while the scope table is printed, so the
// list matches the run. One predicate means the two can never disagree, and
// a filtered plan is still one pass over the same targets.
//
// A run with no filter covers every ecosystem, which is why the answer is a
// question about a pair rather than a second enum with an `All` variant:
// absence already says "all of them", and a variant would be a second way to
// spell the same thing.
//
// WHAT IT REFUSES:
// ================
//
// - A string: the ecosystems are `Manifest::Kind`, the one closed set the
//   whole crate shares.
// - A second list: no module keeps its own ecosystems beside this one.
// - Behaviour: the predicate decides membership, never what a run does.
//=============================================================================//

use crate::Interface::Manifest::{Kind::Kind, Manifest::Manifest};

/// Whether a run scoped to `Scope` includes `Ecosystem`.
pub fn Keep(Ecosystem:Kind, Scope:Option<Kind>) -> bool {
	match Scope {
		Some(Only) => Only == Ecosystem,

		None => true,
	}
}

/// The manifests one scope covers, in discovery order.
pub fn Fn(Targets:&[Manifest], Scope:Option<Kind>) -> Vec<Manifest> {
	let mut Out:Vec<Manifest> = Vec::new();

	for Target in Targets {
		if Keep(Target.Kind, Scope) {
			Out.push(Target.clone());
		}
	}

	Out
}
