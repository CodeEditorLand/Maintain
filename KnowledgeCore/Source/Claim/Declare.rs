//! # Knowledge::Claim::Declare: declare one subscription
//!
//! ## Contract
//!
//! - `Fn(Store, Element, From, Kind, Variant) ->
//!   Result<Store::Workflow::Claim::WorkflowClaim, String>`: writes one claim
//!   record for `(Element, From, Kind, Variant)` under its key, creating the
//!   store if absent.
//! - `MUST` refuse a claim where `Element == From` (mechanism: `Result` returns
//!   an error).
//!
//! ## Limits
//!
//! - Does not verify that a producer exists beyond `Store::Runtime::Poll::Fn`'s
//!   readiness check.

/// Declare one subscription.
///
/// # Errors
///
/// Returns a message when `Element == From`, when the claim cannot be encoded,
/// when the database cannot be opened or created, or when the write fails.
pub fn Declare(
	Store: &Path,

	Element: &str,

	From: &str,

	Kind: &str,

	Variant: &str,
) -> Result<Store::Workflow::Claim::WorkflowClaim, String> {
	if Element == From {
		return Err(format!(
			"`{Element}` claims its own `{Kind}`: a consumer of its own \
			 output has no first round"
		));
	}

	let Claim = Store::Workflow::Claim::WorkflowClaim {
		Element: Element.to_string(),

		From: From.to_string(),

		Kind: Kind.to_string(),

		Schema: Store::Workflow::Claim::SCHEMA::Const.to_string(),

		Variant: Variant.to_string(),
	};

	let Bytes = M!(Store::Foundation::Family::Codec::Encode(&Claim.Key(), &Claim) |> Text)?;

	let Database = M!(Take_Ok_Or(
		Database::KnowledgeDatabase::Open(Store),
		Each,
		_,
		M!(Database::KnowledgeDatabase::Fn(Store) |> Text)?
	));

	M!(Database.Write(Table::Structure::Record::Claim::Const, &Claim.Key(), Bytes.as_slice()) |> Text)?;

	Ok(Claim)
}

use std::path::Path;

use Tabular::Storage::Table;
use ::Knowledge::Database;
