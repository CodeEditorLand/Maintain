//! # Knowledge::Claim: declare a need, and ask who is ready
//!
//! ## What this is
//!
//! Writes a subscription, lists subscriptions, and evaluates them against the
//! published artefacts: which Elements have their inputs, and which are waiting.
//!
//! ## Why it exists
//!
//! The round can only deliver what someone asked for. This is where the asking
//! happens - one record per (consumer, producer, kind) - so the ordering of a build
//! is derived from needs rather than written down.
//!
//! ## What it refuses
//!
//! - A claim on the claiming Element: a consumer of its own output never has a first
//!   round, so it is refused when declared rather than discovered as a hang.
//! - An absent store: reported, never treated as "no claims", because "nothing asked"
//!   and "the store is missing" lead to opposite conclusions.

use std::path::Path;

use crate::Knowledge::{Database, ReadOnly, Record, Table};
use Knowledge::Table;

/// Declare one subscription.
pub fn Declare(
	Store:&Path,

	Element:&str,

	From:&str,

	Kind:&str,

	Variant:&str,
) -> Result<Record::Claim::Type, String> {
	if Element == From {
		return Err(format!(
			"`{Element}` claims its own `{Kind}`: a consumer of its own output has no first round"
		));
	}

	let Claim = Record::Claim::Type {
		Schema:Record::Claim::SCHEMA.to_string(),

		Element:Element.to_string(),

		From:From.to_string(),

		Kind:Kind.to_string(),

		Variant:Variant.to_string(),
	};

	let Bytes = serde_json::to_vec(&Claim).map_err(|Each| format!("{Each}"))?;

	let Database = match Database::Type::Open(Store) {
		Ok(Each) => Each,

		Err(_) => Database::Type::Fn(Store).map_err(|Each| format!("{Each}"))?,
	};

	Database
		.Write(Table::Claim, &Claim.Key(), Bytes.as_slice())
		.map_err(|Each| format!("{Each}"))?;

	Ok(Claim)
}

/// Every declared subscription.
pub fn All(Store:&Path) -> Result<Vec<Record::Claim::Type>, String> {
	if !Store.is_file() {
		return Err(format!("store absent: `{}`", Store.display()));
	}

	let Store_ = ReadOnly::Type::Open(Store).map_err(|Each| format!("{Each}"))?;

	let Rows = Store_.Each(Table::Claim).unwrap_or_default();

	let mut Out = Vec::with_capacity(Rows.len());

	for (Key, Bytes) in Rows {
		let Claim:Record::Claim::Type =
			serde_json::from_slice(&Bytes).map_err(|Each| format!("claim `{Key}`: {Each}"))?;

		Out.push(Claim);
	}

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}

/// Which claims are satisfied by a published artefact, and which are waiting.
///
/// A claim is satisfied when an artefact exists from the same producer with the same
/// kind, and its variant is either empty (all variants) or equal to the claimed one.
pub fn Ready(Store:&Path) -> Result<(Vec<String>, Vec<String>), String> {
	let Claims = All(Store)?;

	let Artefacts = crate::Knowledge::Ask::Fn(Store, None)?;

	let mut Ready = Vec::new();

	let mut Waiting = Vec::new();

	for Each in &Claims {
		let Found = Artefacts.iter().any(|One| {
			One.Element == Each.From
				&& One.Kind == Each.Kind
				&& (One.Variant.is_empty() || Each.Variant.is_empty() || One.Variant == Each.Variant)
		});

		let Line = format!("{}({}/{})", Each.Element, Each.From, Each.Kind);

		if Found {
			Ready.push(Line);
		} else {
			Waiting.push(Line);
		}
	}

	Ok((Ready, Waiting))
}