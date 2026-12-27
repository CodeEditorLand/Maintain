//! # ServiceGraph::Facts: read the generated Rest service facts
//!
//! ## Contract
//!
//! - `Fn(Root) -> Result<(Vec<Service>, Vec<Consumer>), String>`: read the
//!   `services` and `consumers` tables through the canonical
//!   `Build::Contract::Fact::Read` reader with the Store contract/projection
//!   row types (`Store::Contract::Service::Read` and
//!   `Store::Projection::Consumer::Read`); the generated fact tree is read
//!   unless the legacy store path is enabled.
//! - Refuses a missing fact tree/store so callers never silently analyze an
//!   empty graph.
//!
//! ## Limits
//!
//! - Reads only the two tables the graph uses; no other fact table is loaded.
//! - The legacy store path is selected by `Build::Contract::Fact::Read` itself.

/// Read the generated Rest fact tables used by the graph.
///
/// # Errors
///
/// Returns an error when either fact file is missing or malformed.
pub fn Fn(
	Root:&std::path::Path,
) -> Result<
	(
		Vec<crate::ServiceGraph::Model::Service>,
		Vec<crate::ServiceGraph::Model::Consumer>,
	),
	String,
> {
	let Directory =
		Root.join(crate::ServiceGraph::Constants::DefaultFactsDirectory);

	let StorePath = Root.join("Target").join("Knowledge.redb");

	if !Directory.join("services.json").is_file() && !StorePath.is_file() {
		return Err(format!(
			"services.json: missing under {}",
			Directory.display()
		));
	}

	if !Directory.join("consumers.json").is_file() && !StorePath.is_file() {
		return Err(format!(
			"consumers.json: missing under {}",
			Directory.display()
		));
	}

	let Services:Vec<crate::ServiceGraph::Model::Service> =
		crate::Build::Contract::Fact::Read::Fn(
			&StorePath,
			"services",
			Store::Contract::Service::Read,
		)
		.map_err(|Why| format!("services: {Why}"))?;

	let Consumers:Vec<crate::ServiceGraph::Model::Consumer> =
		crate::Build::Contract::Fact::Read::Fn(
			&StorePath,
			"consumers",
			Store::Projection::Consumer::Read,
		)
		.map_err(|Why| format!("consumers: {Why}"))?;

	Ok((Services, Consumers))
}
