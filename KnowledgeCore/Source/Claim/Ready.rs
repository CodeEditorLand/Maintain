//! # Knowledge::Claim::Ready: which claims are satisfied and which wait
//!
//! ## Contract
//!
//! - `Fn(Store) -> Result<(Vec<String>, Vec<String>), String>`: evaluates each
//!   claim through `Store::Runtime::Poll::Fn`, returning ready and waiting
//!   labels.
//!
//! ## Limits
//!
//! - Delegates the readiness rule to `Store::Runtime::Poll::Fn`; a second copy
//!   here would drift.

/// Which claims are satisfied by a published artefact, and which are waiting.
///
/// Delegates to `Store::Runtime::Poll::Fn`, the one function that decides
/// readiness: it checks the producer, the kind, the variant, and that the bytes
/// at the record's address still hash to its digest. A second copy of the rule
/// here would drift - and would not verify the bytes.
///
/// # Errors
///
/// Returns a message from `All::Fn` or from `Store::Runtime::Poll::Fn` when a
/// claim cannot be evaluated.
pub fn Ready(Store: &Path) -> Result<(Vec<String>, Vec<String>), String> {
	let Claim = super::All::Fn(Store)?;

	let mut Ready = Vec::new();

	let mut Waiting = Vec::new();

	for Each in &Claim {
		let Outcome = Store::Runtime::Poll::Fn(
			Store,
			&[Store::Runtime::Poll::Need::PollNeed {
				From: &Each.From,

				Kind: &Each.Kind,

				Variant: &Each.Variant,
			}],
		)?;

		let Line = format!("{}({})", Each.Element, Outcome.Waiting.join(", "));

		if Outcome.Ready {
			Ready
				.push(format!("{}({}/{})", Each.Element, Each.From, Each.Kind));
		} else {
			Waiting.push(Line);
		}
	}

	Ok((Ready, Waiting))
}

use std::path::Path;
