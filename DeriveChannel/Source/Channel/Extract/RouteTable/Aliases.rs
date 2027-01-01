//! # DeriveChannel::Channel::Extract::RouteTable::Aliases: Read the `(Channel, Prefix)` rows of the `Alias` constant.
//!
//! ## Contract
//!
//! - `Fn`: read the `(Channel, Prefix)` rows of the `Alias` constant.
//!
//! ## Limits
//!
//! - One leaf of `DeriveChannel::Channel::Extract::RouteTable`; the parent
//!   module owns the shared contract.

/// Read the `(Channel, Prefix)` rows of the `Alias` constant.
pub fn Fn(
	Expression: &syn::Expr,

	Path: &str,
) -> Result<Vec<Alias::ProjectAlias>, Vec<String>> {
	let Rows = ::Derive::Table::Row::Fn(Expression, Path, "alias", 2)?;

	let mut Out: Vec<Alias::ProjectAlias> = Vec::new();

	for Texts in Rows {
		let [Channel, Prefix] = Texts.as_slice() else {
			return Err(vec![format!(
				"{Path}: alias row does not have two fields"
			)]);
		};

		Out.push(Alias::ProjectAlias {
			Channel: Channel.clone(),

			Prefix: Prefix.clone(),
		});
	}

	Ok(Out)
}

use crate::Channel::Project::Alias;
