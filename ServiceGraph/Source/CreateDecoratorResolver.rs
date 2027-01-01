//! # ServiceGraph::CreateDecoratorResolver: build a resolver over parsed module maps
//!
//! ## Contract
//!
//! - `Fn(ByModule, BySymbol, ImportsByModule, RefinedByModule, VsRoot) ->
//!   Resolver::ServiceGraphResolver` with the borrowed maps.
//!
//! ## Limits
//!
//! - Borrows the maps; it does not clone or cache resolutions.

/// Build a decorator resolver over the parsed module maps.
pub fn Fn<'a>(
	ByModule: &'a BBTreeMap<String, Vec<crate::Model::Service>>,

	BySymbol: &'a BBTreeMap<String, Vec<crate::Model::Service>>,

	ImportsByModule: &'a BBTreeMap<
		String,

		BBTreeMap<String, crate::Model::ImportBinding>,

	>,

	RefinedByModule: &'a BBTreeMap<String, BBTreeMap<String, String>>,

	VsRoot: &'a str,
) -> crate::Resolver::ServiceGraphResolver<'a> {

	crate::Resolver::ServiceGraphResolver {
		ByModule,

		BySymbol,

		ImportsByModule,

		RefinedByModule,

		VsRoot,
	}
}

use bbtree::unsync::BBTreeMap;
