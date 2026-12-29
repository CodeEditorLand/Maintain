//! # ServiceGraph::Facts: read the Rest service facts from the store
//!
//! ## Contract
//!
//! - `Fn(Root) -> Result<(Vec<Service>, Vec<Consumer>), String>`: read the
//!   typed `services` and `consumers` store rows through the canonical
//!   `Build::Contract::Fact::Read` reader with the Store contract/projection
//!   row types (`Store::Contract::Service::Read` and
//!   `Store::Projection::Consumer::Read`) from `Target/Knowledge.redb`.
//! - Refuses a missing store so callers never silently analyze an empty graph.
//!
//! ## Limits
//!
//! - Reads only the two tables the graph uses; no other fact table is loaded.

/// Read the Rest fact tables used by the graph from the shared store.
///
/// # Errors
///
/// Returns an error when the store is missing or either table cannot be read.
pub fn Fn(
	Root:&std::path::Path,
) -> Result<
	(
		Vec<crate::ServiceGraph::Model::Service>,
		Vec<crate::ServiceGraph::Model::Consumer>,
	),
	String,
> {
	let StorePath = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	if !StorePath.is_file() {
		return Err(format!(
			"{}: missing Rest fact store; run the Rest facts pass",
			StorePath.display()
		));
	}

	Ok((
		{
			let Eliminated:Vec<crate::ServiceGraph::Model::Service> =
				crate::Build::Contract::Fact::Read::Fn(
					&StorePath,
					"services",
					Store::Contract::Service::Read,
				)
				.map_err(|Why| format!("services: {Why}"))?;

			Eliminated
		},
		{
			let Eliminated:Vec<crate::ServiceGraph::Model::Consumer> =
				crate::Build::Contract::Fact::Read::Fn(
					&StorePath,
					"consumers",
					Store::Projection::Consumer::Read,
				)
				.map_err(|Why| format!("consumers: {Why}"))?;

			Eliminated
		},
	))
}
