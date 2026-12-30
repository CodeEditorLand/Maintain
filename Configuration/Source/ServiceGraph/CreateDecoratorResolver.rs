//! # ServiceGraph::CreateDecoratorResolver: build a resolver over parsed module maps
//!
//! ## Contract
//!
//! - `Fn(ByModule, BySymbol, ImportsByModule, RefinedByModule, VsRoot) ->
//!   Resolver::Struct` with the borrowed maps.
//!
//! ## Limits
//!
//! - Borrows the maps; it does not clone or cache resolutions.

/// Build a decorator resolver over the parsed module maps.
pub fn Fn<'a>(
	ByModule:&'a BBTreeMap<String, Vec<crate::ServiceGraph::Model::Service>>,

	BySymbol:&'a BBTreeMap<String, Vec<crate::ServiceGraph::Model::Service>>,

	ImportsByModule:&'a BBTreeMap<
		String,
		BBTreeMap<String, crate::ServiceGraph::Model::ImportBinding>,
	>,

	RefinedByModule:&'a BBTreeMap<String, BBTreeMap<String, String>>,

	VsRoot:&'a str,
) -> crate::ServiceGraph::Resolver::Struct<'a> {
	crate::ServiceGraph::Resolver::Struct {
		ByModule,

		BySymbol,

		ImportsByModule,

		RefinedByModule,

		VsRoot,
	}
}

use bbtree::unsync::BBTreeMap;
