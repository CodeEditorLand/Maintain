//! # Knowledge::Claim: declare a need, and ask who is ready
//!
//! ## Contract
//!
//! - `Declare(Store, Element, From, Kind, Variant) ->
//!   Result<Store::Claim::Type, String>`: writes one claim record for
//!   `(Element, From, Kind, Variant)` under its key, creating the store if
//!   absent.
//! - `All(Store) -> Result<Vec<Store::Claim::Type>, String>`: returns every
//!   declared claim from one snapshot.
//! - `Ready(Store) -> Result<(Vec<String>, Vec<String>), String>`: evaluates
//!   each claim through `Store::Poll::Fn`, returning ready and waiting labels.
//! - `Declare_All(Store) -> Result<usize, String>`: declares the static
//!   `Declared` table and returns how many it declared.
//! - `MUST` refuse a claim where `Element == From` (mechanism: `Result` returns
//!   an error).
//! - Refuses an absent store in `All`/`Ready` (mechanism: `Store.is_file` guard
//!   returns `Result`).
//!
//! ## Limits
//!
//! - `Declared` carries one need (`Mountain` from `Sky`, `Pages`, empty
//!   variant); `Declare_All` does not discover needs.
//! - Does not verify that a producer exists beyond `Store::Poll`'s readiness
//!   check.
//!
//! Cohesive mechanism: `Declare`, `All`, `Ready`, `Declare_All` and `Declared`
//! share one claim record and store contract.

use std::path::Path;

use Tabular::Table;

use crate::Knowledge::Database;

/// Declare one subscription.
///
/// # Errors
///
/// Returns a message when `Element == From`, when the claim cannot be encoded,
/// when the database cannot be opened or created, or when the write fails.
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
		Element:Element.to_string(),

		From:From.to_string(),

		Kind:Kind.to_string(),

		Schema:Store::Claim::SCHEMA.to_string(),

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
///
/// # Errors
///
/// Returns a message when the store file is absent or the snapshot cannot be
/// loaded.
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
///
/// # Errors
///
/// Returns a message from `All` or from `Store::Poll::Fn` when a claim cannot
/// be evaluated.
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
///
/// # Errors
///
/// Returns the first error from `Declare`.
pub fn Declare_All(Store:&Path) -> Result<usize, String> {

	let mut Count = 0usize;

	for &(Element, From, Kind, Variant) in Declared {
		Declare(Store, Element, From, Kind, Variant)?;

		Count += 1;
	}

	Ok(Count)
}
