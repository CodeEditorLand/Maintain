//! # Update::Refuse: decide whether one write is refused, and say why
//!
//! ## Contract
//!
//! - `Fn(<Resolved>, <Target>, <Name>, <Parsed>) -> Option<Refusal::Struct>`:
//!   decides whether one write to one entry is refused, in order: vendored
//!   boundary, unreadable manifest, policy reject list.
//! - `MUST` refuse a manifest inside `Dependency/` unless
//!   `dangerous.dependents` is true, before any entry is judged (mechanism:
//!   first branch returning `Some`).
//! - `MUST` refuse an unparsed manifest under the name `*` (mechanism: `Parsed`
//!   check).
//! - `MUST` permit a name in the ecosystem's `Allow` list even when it also
//!   appears in `Reject` (mechanism: `Permits` OR).
//! - `MUST` return `None` only when every rule is satisfied (mechanism:
//!   `Option`).
//!
//! ## Limits
//!
//! - Does not re-derive the boundary or the reject list elsewhere; the plan
//!   asks here.
//! - Does not judge or repair; a refusal carries the reason and is never acted
//!   on.
//! - Does not say why a permitted entry is permitted; it returns `None`.
//!
//! Implementation detail: `Unreadable`, `Rejected` and `Permits` are used by
//! `Fn` alone, and each names one of the three rules.

use crate::{
	Manifest::{Kind, Struct},
	Update::Plan::Refusal,
};

/// Decide whether one write to one entry is refused, and why.
///
/// `Parsed` is the caller's finding about the file, not about the entry: a
/// manifest that would not parse cannot be planned against at all, so the
/// whole file is refused under the name `*`.
pub fn Fn(
	Resolved:&crate::Policy::Struct,

	Target:&Struct,

	Name:&str,

	Parsed:bool,
) -> Option<Refusal::Struct> {

	if Target.Dependent && !Resolved.Dangerous.Dependents {
		return Some(Refusal::Struct {
			File:Target.Path.clone(),
			Name:Name.to_string(),
			Reason:"inside Dependency/ - needs dangerous.dependents"
				.to_string(),
		});
	}

	if !Parsed {
		return Some(Refusal::Struct {
			File:Target.Path.clone(),
			Name:Name.to_string(),
			Reason:Unreadable(&Target.Kind).to_string(),
		});
	}

	if !Permits(Resolved, &Target.Kind, Name) {
		return Some(Refusal::Struct {
			File:Target.Path.clone(),
			Name:Name.to_string(),
			Reason:format!("rejected by {}", Rejected(&Target.Kind)),
		});
	}

	None
}

/// The reason a manifest cannot be planned against at all.
fn Unreadable(Kind:&Kind::Enum) -> &'static str {

	match Kind {
		Kind::Enum::Cargo => "not readable as a Cargo manifest",

		Kind::Enum::NPM => "not parseable as JSON - ncu skipped",

		Kind::Enum::Python => "not readable as a Python manifest",
	}
}

/// The policy list that refuses a name in this ecosystem.
fn Rejected(Kind:&Kind::Enum) -> &'static str {

	match Kind {
		Kind::Enum::Cargo => "Policy.cargo.reject",

		Kind::Enum::NPM => "Policy.npm.reject",

		Kind::Enum::Python => "Policy.python.reject",
	}
}

/// Whether the policy lets a pass move `Name` in this ecosystem.
fn Permits(
	Resolved:&crate::Policy::Struct,

	Kind:&Kind::Enum,

	Name:&str,
) -> bool {

	let (Allow, Reject) = match Kind {
		Kind::Enum::Cargo => (&Resolved.Cargo.Allow, &Resolved.Cargo.Reject),

		Kind::Enum::NPM => (&Resolved.NPM.Allow, &Resolved.NPM.Reject),

		Kind::Enum::Python => (&Resolved.Python.Allow, &Resolved.Python.Reject),
	};

	Allow.iter().any(|Each| Each.as_str() == Name)

		|| !Reject.iter().any(|Each| Each.as_str() == Name)
}
