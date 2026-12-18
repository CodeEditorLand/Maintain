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

use crate::Knowledge::Database;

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

	let Bytes = M!(serde_json::to_vec(&Claim) |> Text)?;

	let Database = M!(Take_Ok_Or(
		Database::Type::Open(Store),
		Each,
		_,
		M!(Database::Type::Fn(Store) |> Text)?
	));

	M!(Database.Write(Table::Claim, &Claim.Key(), Bytes.as_slice()) |> Text)?;

	Ok(Claim)
}

/// Every declared subscription, read in the one snapshot open.
pub fn All(Store:&Path) -> Result<Vec<Store::Claim::Type>, String> {
	M!(Guard(Store.is_file(), format!("store absent: `{}`", Store.display())));

	let Snapshot = Store::Snapshot::Load(Store)?;

	Ok(Snapshot.Claims)
}

/// Which claims are satisfied by a published artefact, and which are waiting.
///
/// Delegates to `Store::Poll`, the one function that decides readiness: it
/// checks the producer, the kind, the variant, and that the bytes at the
/// record's address still hash to its digest. A second copy of the rule here
/// would drift - and would not verify the bytes.
pub fn Ready(Store:&Path) -> Result<(Vec<String>, Vec<String>), String> {
	let Claim = All(Store)?;

	let mut Ready = Vec::new();

	let mut Waiting = Vec::new();

	for Each in &Claim {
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

/// The needs the build declares: `(Element, From, Kind, Variant)`.
const Declared:&[(&str, &str, &str, &str)] =
	&[("Mountain", "Sky", "Pages", "")];

/// Declare every declared claim into the store.
pub fn Declare_All(Store:&Path) -> Result<usize, String> {
	let mut Count = 0usize;

	for &(Element, From, Kind, Variant) in Declared {
		Declare(Store, Element, From, Kind, Variant)?;

		Count += 1;
	}

	Ok(Count)
}
