//! # Derive::Channel::Extract::RouteTable::Swallows: Read the `(Channel, Kind, Owner)` rows of the `Swallow` constant.
//!
//! ## Contract
//!
//! - `Fn`: read the `(Channel, Kind, Owner)` rows of the `Swallow` constant.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Channel::Extract::RouteTable`; the parent module owns
//!   the shared contract.

/// Read the `(Channel, Kind, Owner)` rows of the `Swallow` constant.
pub(crate) fn Fn(
	Expression:&syn::Expr,

	Path:&str,
) -> Result<Vec<Swallow::Struct>, Vec<String>> {

	let Rows = crate::Derive::Table::Row::Fn(Expression, Path, "swallow", 3)?;

	let mut Out:Vec<Swallow::Struct> = Vec::new();

	for Texts in Rows {
		let [Channel, Kind, Owner] = Texts.as_slice() else {
			return Err(vec![format!(
				"{Path}: swallow row does not have three fields"
			)]);
		};

		Out.push(Swallow::Struct {
			Channel:Channel.clone(),

			Kind:Kind.clone(),

			Owner:Owner.clone(),
		});
	}

	Ok(Out)
}

use crate::Derive::Channel::Project::Swallow;
