//! # Derive::Reverse::Validate::KindsOf: Resolve the route kinds for one key.
//!
//! ## Contract
//!
//! - `Fn`: Resolve the route kinds for one key.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Reverse::Validate`; the parent module owns the shared
//!   contract.

use crate::Derive::Reverse::Project::Policy;
use crate::Derive::Reverse::Protocol::Struct::Struct as Protocol;
use crate::Derive::Reverse::Sender::Found::Struct as Sender;
use crate::Runtime::Error::{Enum, Result::Type};

/// Resolve the route kinds for one key.
///
/// # Errors
///
/// Returns `Enum::Manifest` when no kind can be derived and no override exists,
/// or when the kind is not `Notification`/`Request`.
pub(crate) fn Fn(
	Key:&str,

	Policy:&Policy::Struct::Struct,

	Sender:&Sender,

	Facts:&Protocol,

	Shapes:&[&str],

	Proxies:&[&str],
) -> Type<Vec<String>> {
	let Kinds:Vec<String> = match Policy.RouteKinds.get(Key) {
		Some(Override) => Override.Kinds.clone(),

		None => {
			match Sender.Kinds.get(Key) {
				Some(Kinds) if !Kinds.is_empty() => {
					Kinds.iter().cloned().collect()
				},

				_ => crate::Derive::Reverse::Validate::Signature_Kinds::Fn(
					Key, Facts, Shapes, Proxies,
				)?,
			}
		},
	};

	if Kinds.is_empty() {
		return Err(Enum::Manifest(format!(
			"reverse: `{Key}` has no route kind; add it to RouteKindOverrides"
		)));
	}

	for Kind in &Kinds {
		if Kind != "Notification" && Kind != "Request" {
			return Err(Enum::Manifest(format!(
				"reverse: `{Key}` has unknown kind `{Kind}`"
			)));
		}
	}

	let mut Sorted = Kinds;

	Sorted.sort();

	Sorted.dedup();

	Ok(Sorted)
}
