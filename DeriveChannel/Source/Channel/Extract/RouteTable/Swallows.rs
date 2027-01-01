//! # DeriveChannel::Channel::Extract::RouteTable::Swallows: Read the `(Channel, Kind, Owner)` rows of the `Swallow` constant.
//!
//! ## Contract
//!
//! - `Fn`: read the `(Channel, Kind, Owner)` rows of the `Swallow` constant.
//!
//! ## Limits
//!
//! - One leaf of `DeriveChannel::Channel::Extract::RouteTable`; the parent
//!   module owns the shared contract.

/// Read the `(Channel, Kind, Owner)` rows of the `Swallow` constant.
pub fn Fn(
	Expression: &syn::Expr,

	Path: &str,
) -> Result<Vec<Swallow::ProjectSwallow>, Vec<String>> {
	let Rows = ::Derive::Table::Row::Fn(Expression, Path, "swallow", 3)?;

	let mut Out: Vec<Swallow::ProjectSwallow> = Vec::new();

	for Texts in Rows {
		let [Channel, Kind, Owner] = Texts.as_slice() else {
			return Err(vec![format!(
				"{Path}: swallow row does not have three fields"
			)]);
		};

		Out.push(Swallow::ProjectSwallow {
			Channel: Channel.clone(),

			Kind: Kind.clone(),

			Owner: Owner.clone(),
		});
	}

	Ok(Out)
}

use crate::Channel::Project::Swallow;
