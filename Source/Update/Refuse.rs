
//! # Update::Refuse: decide whether one write is refused, and say why
//!
//! ## What this is
//!
//! The one refusal rule an update pass asks before it writes: the vendored
//! boundary, an unreadable manifest, and the policy's reject list, in that
//! order.
//!
//! ## Why it exists
//!
//! Three rules can stop a write, and a pass that applies them in three
//! places will eventually apply them differently: one verb forgetting the
//! vendored boundary, another honouring a reject list, a third quietly
//! skipping a manifest it could not read. Keeping the decision in one
//! function means every refusal is the same decision taken the same way, and
//! every one of them carries the reason a reader needs to change it. The
//! order is part of the answer: a manifest inside the vendored tree is
//! refused as vendored even when its entries are also rejected, because the
//! boundary is the stronger fact, and an unreadable file is refused before
//! any entry of it is judged.
//!
//! ## What it refuses
//!
//! - Silence: the answer is a refusal with a reason, or nothing, and
//!   nothing means every rule was satisfied.
//! - A second opinion: the plan asks here and does not re-derive the
//!   boundary or the reject list itself.
//! - A guess at intent: a name the policy allows is allowed, even when the
//!   same list also rejects it.
//!
//! Implementation detail: `Unreadable`, `Rejected` and `Permits` are used by
//! `Fn` alone, and each names one of the three rules.

use crate::Manifest::{Kind, Struct};
use crate::Update::Plan::Refusal;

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
			File: Target.Path.clone(),
			Name: Name.to_string(),
			Reason: "inside Dependency/ - needs dangerous.dependents"
				.to_string(),
		});
	}

	if !Parsed {
		return Some(Refusal::Struct {
			File: Target.Path.clone(),
			Name: Name.to_string(),
			Reason: Unreadable(&Target.Kind).to_string(),
		});
	}

	if !Permits(Resolved, &Target.Kind, Name) {
		return Some(Refusal::Struct {
			File: Target.Path.clone(),
			Name: Name.to_string(),
			Reason: format!("rejected by {}", Rejected(&Target.Kind)),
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

		Kind::Enum::Python => {
			(&Resolved.Python.Allow, &Resolved.Python.Reject)
		}
	};

	Allow.iter().any(|Each| Each.as_str() == Name)
		|| !Reject.iter().any(|Each| Each.as_str() == Name)
}
