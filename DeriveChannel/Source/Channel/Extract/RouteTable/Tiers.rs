//! # DeriveChannel::Channel::Extract::RouteTable::Tiers: Read the `(Prefix, Capability)` rows of the `Tier` constant.
//!
//! ## Contract
//!
//! - `Fn`: read the `(Prefix, Capability)` rows of the `Tier` constant.
//!
//! ## Limits
//!
//! - One leaf of `DeriveChannel::Channel::Extract::RouteTable`; the parent
//!   module owns the shared contract.

/// Read the `(Prefix, Capability)` rows of the `Tier` constant.
pub fn Fn(
	Expression: &syn::Expr,

	Path: &str,
) -> Result<Vec<Tier::ProjectTier>, Vec<String>> {
	let Rows = ::Derive::Table::Row::Fn(Expression, Path, "tier", 2)?;

	let mut Out: Vec<Tier::ProjectTier> = Vec::new();

	for Texts in Rows {
		let [Prefix, Capability] = Texts.as_slice() else {
			return Err(vec![format!(
				"{Path}: tier row does not have two fields"
			)]);
		};

		Out.push(Tier::ProjectTier {
			Prefix: Prefix.clone(),

			Capability: Capability.clone(),
		});
	}

	Ok(Out)
}

use crate::Channel::Project::Tier;
