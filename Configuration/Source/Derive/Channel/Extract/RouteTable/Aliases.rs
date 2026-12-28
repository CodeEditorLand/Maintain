//! # Derive::Channel::Extract::RouteTable::Aliases: Read the `(Channel, Prefix)` rows of the `Alias` constant.
//!
//! ## Contract
//!
//! - `Fn`: read the `(Channel, Prefix)` rows of the `Alias` constant.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Channel::Extract::RouteTable`; the parent module owns
//!   the shared contract.

/// Read the `(Channel, Prefix)` rows of the `Alias` constant.
pub(crate) fn Fn(
	Expression:&syn::Expr,

	Path:&str,
) -> Result<Vec<Alias::Struct>, Vec<String>> {

	let Rows = crate::Derive::Table::Row::Fn(Expression, Path, "alias", 2)?;

	let mut Out:Vec<Alias::Struct> = Vec::new();

	for Texts in Rows {
		let [Channel, Prefix] = Texts.as_slice() else {
			return Err(vec![format!(
				"{Path}: alias row does not have two fields"
			)]);
		};

		Out.push(Alias::Struct {
			Channel:Channel.clone(),

			Prefix:Prefix.clone(),
		});
	}

	Ok(Out)
}

use crate::Derive::Channel::Project::Alias;
