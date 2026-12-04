//=============================================================================//
// File Path: Element/Maintain/Source/Function/Update/Refuse.rs
//=============================================================================//
// Module: Refuse
//
// Brief Description: Decide whether one write is refused, and say why.
//
// WHY THIS EXISTS:
// ================
//
// Three rules can stop a write, and a pass that applies them in three
// places will eventually apply them differently: one verb forgetting the
// vendored boundary, another honouring a reject list, a third quietly
// skipping a manifest it could not read. Keeping the decision in one
// function means every refusal is the same decision taken the same way,
// and every one of them carries the reason a reader needs to change it.
// The order is part of the answer: a manifest inside the vendored tree is
// refused as vendored even when its entries are also rejected, because the
// boundary is the stronger fact, and an unreadable file is refused before
// any entry of it is judged.
//
// WHAT IT REFUSES:
// ================
//
// - Silence: the answer is a refusal with a reason, or nothing, and
//   nothing means every rule was satisfied.
// - A second opinion: the plan asks here and does not re-derive the
//   boundary or the reject list itself.
// - A guess at intent: a name the policy allows is allowed, even when the
//   same list also rejects it.
//=============================================================================//

use crate::Interface::{
	Manifest::{Kind::Kind, Manifest::Manifest},
	Plan::Refusal::Refusal,
	Policy::Policy::Policy,
};

/// Decide whether one write to one entry is refused, and why.
///
/// `Parsed` is the caller's finding about the file, not about the entry: a
/// manifest that would not parse cannot be planned against at all, so the
/// whole file is refused under the name `*`.
pub fn Fn(
	Resolved:&Policy,
	Target:&Manifest,
	Name:&str,
	Parsed:bool,
) -> Option<Refusal> {
	if Target.Dependent && !Resolved.Dangerous.Dependents {
		return Some(Refusal {
			File: Target.Path.clone(),
			Name: Name.to_string(),
			Reason: "inside Dependency/ - needs dangerous.dependents"
				.to_string(),
		});
	}

	if !Parsed {
		return Some(Refusal {
			File: Target.Path.clone(),
			Name: Name.to_string(),
			Reason: Unreadable(&Target.Kind).to_string(),
		});
	}

	if !Permits(Resolved, &Target.Kind, Name) {
		return Some(Refusal {
			File: Target.Path.clone(),
			Name: Name.to_string(),
			Reason: format!("rejected by {}", Rejected(&Target.Kind)),
		});
	}

	None
}

/// The reason a manifest cannot be planned against at all.
fn Unreadable(Kind:&Kind) -> &'static str {
	match Kind {
		Kind::Cargo => "not readable as a Cargo manifest",

		Kind::NPM => "not parseable as JSON - ncu skipped",

		Kind::Python => "not readable as a Python manifest",
	}
}

/// The policy list that refuses a name in this ecosystem.
fn Rejected(Kind:&Kind) -> &'static str {
	match Kind {
		Kind::Cargo => "Policy.cargo.reject",

		Kind::NPM => "Policy.npm.reject",

		Kind::Python => "Policy.python.reject",
	}
}

/// Whether the policy lets a pass move `Name` in this ecosystem.
fn Permits(Resolved:&Policy, Kind:&Kind, Name:&str) -> bool {
	let (Allow, Reject) = match Kind {
		Kind::Cargo => (&Resolved.Cargo.Allow, &Resolved.Cargo.Reject),

		Kind::NPM => (&Resolved.NPM.Allow, &Resolved.NPM.Reject),

		Kind::Python => (&Resolved.Python.Allow, &Resolved.Python.Reject),
	};

	Allow.iter().any(|Each| Each.as_str() == Name)
		|| !Reject.iter().any(|Each| Each.as_str() == Name)
}
