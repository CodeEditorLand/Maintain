//! # DeriveReverse::Reverse::Validate::Signature_Kinds: Derive the kind from the ext-host method signature.
//!
//! ## Contract
//!
//! - `Fn`: Derive the kind from the ext-host method signature.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Validate`; the parent module owns the
//!   shared contract.

/// Derive the kind from the ext-host method signature.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a shape/method has no signature or the
/// targets disagree on the kind.
pub fn Fn(
	Key: &str,

	Facts: &Protocol,

	Shapes: &[&str],

	Proxies: &[&str],
) -> ErrorResultType<Vec<String>> {
	let mut Kinds: BBTreeSet<String> = BBTreeSet::new();

	for (Shape, Proxy) in Shapes.iter().zip(Proxies.iter()) {
		let Signature =
			Facts.Members.get(*Shape).and_then(|Each| Each.get(*Proxy));

		if (match Signature {
			Some(Each) => Each,

			None => {
				return Err(RuntimeErrorEnum::Manifest(format!(
					"reverse: `{Key}` has no signature for `{Shape}.{Proxy}`; add it to RouteKindOverrides"
				)));
			},
		}).rsplit(':').next().unwrap_or("").trim().starts_with("void") {
			Kinds.insert(String::from("Notification"));
		} else {
			Kinds.insert(String::from("Request"));
		}
	}

	if Kinds.len() > 1 {
		return Err(RuntimeErrorEnum::Manifest(format!(
			"reverse: `{Key}` targets mix notification and request signatures; add it to RouteKindOverrides"
		)));
	}

	Ok(Kinds.into_iter().collect())
}

use bbtree::unsync::BBTreeSet;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::Reverse::Protocol::Struct::ReverseProtocolRow as Protocol;
