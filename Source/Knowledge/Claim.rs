//! # Knowledge::Claim: declare a need, and ask who is ready
//!
//! ## What this is
//!
//! Writes a subscription, lists subscriptions, and evaluates them against the
//! published artefacts: which Elements have their inputs, and which are
//! waiting.
//!
//! ## Why it exists
//!
//! The round can only deliver what someone asked for. This is where the asking
//! happens - one record per (consumer, producer, kind) - so the ordering of a
//! build is derived from needs rather than written down.
//!
//! ## What it refuses
//!
//! - A claim on the claiming Element: a consumer of its own output never has a
//!   first round, so it is refused when declared rather than discovered as a
//!   hang.
//! - An absent store: reported, never treated as "no claims", because "nothing
//!   asked" and "the store is missing" lead to opposite conclusions.

use std::path::Path;

use Store::Table;

use crate::Knowledge::{Database, ReadOnly};

/// Declare one subscription.
pub fn Declare(
	Store:&Path,

	Element:&str,

	From:&str,

	Kind:&str,

	Variant:&str,
) -> Result<Store::Claim::Type, String> {
	if Element == From {
		return Err(format!(
			"`{Element}` claims its own `{Kind}`: a consumer of its own \
			 output has no first round"
		));
	}

	let Claim = Store::Claim::Type {
		Schema:Store::Claim::SCHEMA.to_string(),

		Element:Element.to_string(),

		From:From.to_string(),

		Kind:Kind.to_string(),

		Variant:Variant.to_string(),
	};

	let Bytes = serde_json::to_vec(&Claim).map_err(|Each| format!("{Each}"))?;

	let Database = match Database::Type::Open(Store) {
		Ok(Each) => Each,

		Err(_) => {
			Database::Type::Fn(Store).map_err(|Each| format!("{Each}"))?
		},
	};

	Database
		.Write(Table::Claim, &Claim.Key(), Bytes.as_slice())
		.map_err(|Each| format!("{Each}"))?;

	Ok(Claim)
}

/// Every declared subscription.
pub fn All(Store:&Path) -> Result<Vec<Store::Claim::Type>, String> {
	if !Store.is_file() {
		return Err(format!("store absent: `{}`", Store.display()));
	}

	let Store_ =
		ReadOnly::Type::Open(Store).map_err(|Each| format!("{Each}"))?;

	let Rows = Store_.Each(Table::Claim).unwrap_or_default();

	let mut Out = Vec::with_capacity(Rows.len());

	for (Key, Bytes) in Rows {
		let Claim:Store::Claim::Type = serde_json::from_slice(&Bytes)
			.map_err(|Each| format!("claim `{Key}`: {Each}"))?;

		Out.push(Claim);
	}

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}

/// Which claims are satisfied by a published artefact, and which are waiting.
///
/// Delegates to `Store::Poll`, the one function that decides readiness: it
/// checks the producer, the kind, the variant, and that the bytes at the
/// record's address still hash to its digest. A second copy of the rule here
/// would drift - and would not verify the bytes.
pub fn Ready(Store:&Path) -> Result<(Vec<String>, Vec<String>), String> {
	let Claims = All(Store)?;

	let mut Ready = Vec::new();

	let mut Waiting = Vec::new();

	for Each in &Claims {
		let Outcome = Store::Poll::Fn(
			Store,
			&[Store::Poll::Need {
				From:&Each.From,

				Kind:&Each.Kind,

				Variant:&Each.Variant,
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
