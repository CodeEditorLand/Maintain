//! # Update::Planning::Refuse: decide whether one write is refused, and say why
//!
//! ## Contract
//!
//! - `Fn(<Resolved>, <Target>, <Name>, <Parsed>) ->
//!   Option<Refusal::ModelRefusal>`: decides whether one write to one entry is
//!   refused, in order: vendored boundary, unreadable manifest, policy reject
//!   list.
//! - `MUST` refuse a manifest inside `Dependency/` unless
//!   `dangerous.dependents` is true, before any entry is judged (mechanism:
//!   first branch returning `Some`).
//! - `MUST` refuse an unparsed manifest under the name `*` (mechanism: `Parsed`
//!   check).
//! - `MUST` permit a name in the ecosystem's `Allow` list even when it also
//!   appears in `Reject` (mechanism: `Rule::Permits::Fn` OR).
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
//! Implementation detail: `Rule::Unreadable::Fn`, `Rule::Rejected::Fn` and
//! `Rule::Permits::Fn` are used by `Fn` alone, and each names one of the three
//! rules.

pub mod Rule;

/// Decide whether one write to one entry is refused, and why.
///
/// `Parsed` is the caller's finding about the file, not about the entry: a
/// manifest that would not parse cannot be planned against at all, so the
/// whole file is refused under the name `*`.
pub fn Fn(
	Resolved: &crate::Policy::MaintainPolicy,

	Target: &ManifestManifest,

	Name: &str,

	Parsed: bool,
) -> Option<Refusal::ModelRefusal> {
	if Target.Dependent && !Resolved.Dangerous.Dependents {
		return Some(Refusal::ModelRefusal {
			File: Target.Path.clone(),
			Name: Name.to_string(),
			Reason: "inside Dependency/ - needs dangerous.dependents"
				.to_string(),
		});
	}

	if !Parsed {
		return Some(Refusal::ModelRefusal {
			File: Target.Path.clone(),
			Name: Name.to_string(),
			Reason: crate::Update::Planning::Refuse::Rule::Unreadable::Fn(
				&Target.Kind,
			)
			.to_string(),
		});
	}

	if !crate::Update::Planning::Refuse::Rule::Permits::Fn(
		Resolved,
		&Target.Kind,
		Name,
	) {
		return Some(Refusal::ModelRefusal {
			File: Target.Path.clone(),
			Name: Name.to_string(),
			Reason: format!(
				"rejected by {}",
				crate::Update::Planning::Refuse::Rule::Rejected::Fn(
					&Target.Kind
				)
			),
		});
	}

	None
}

use ::Manifest::{Kind, ManifestManifest};

use crate::Update::Planning::Plan::Model::Refusal;
