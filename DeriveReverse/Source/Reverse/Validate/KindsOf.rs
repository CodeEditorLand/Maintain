//! # DeriveReverse::Reverse::Validate::KindsOf: Resolve the route kinds for one key.
//!
//! ## Contract
//!
//! - `Fn`: Resolve the route kinds for one key.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Validate`; the parent module owns the
//!   shared contract.

/// Resolve the route kinds for one key.
///
/// # Errors
///
/// Returns `Enum::Manifest` when no kind can be derived and no override exists,
/// or when the kind is not `Notification`/`Request`.
pub fn Fn(
	Key: &str,

	Policy: &Policy::Struct::ProjectPolicy,

	Sender: &Sender,

	Facts: &Protocol,

	Shapes: &[&str],

	Proxies: &[&str],
) -> ErrorResultType<Vec<String>> {
	let Kinds: Vec<String> = match Policy.RouteKinds.get(Key) {
		Some(Override) => Override.Kinds.clone(),

		None => {
			match Sender.Kinds.get(Key) {
				Some(Kinds) if !Kinds.is_empty() => {
					Kinds.iter().cloned().collect()
				},

				_ => {
					crate::Reverse::Validate::Signature_Kinds::Fn(
						Key, Facts, Shapes, Proxies,
					)?
				},
			}
		},
	};

	if Kinds.is_empty() {
		return Err(RuntimeErrorEnum::Manifest(format!(
			"reverse: `{Key}` has no route kind; add it to RouteKindOverrides"
		)));
	}

	for Kind in &Kinds {
		if Kind != "Notification" && Kind != "Request" {
			return Err(RuntimeErrorEnum::Manifest(format!(
				"reverse: `{Key}` has unknown kind `{Kind}`"
			)));
		}
	}

	let mut Sorted = Kinds;

	Sorted.sort();

	Sorted.dedup();

	Ok(Sorted)
}

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::Reverse::{
	Project::Policy,
	Protocol::Struct::ReverseProtocolRow as Protocol,
	Sender::Found::SenderFound as Sender,
};
