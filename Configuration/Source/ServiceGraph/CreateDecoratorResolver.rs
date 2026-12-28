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
	ByModule:&'a std::collections::BTreeMap<
		String,

		Vec<crate::ServiceGraph::Model::Service>,

	>,

	BySymbol:&'a std::collections::BTreeMap<
		String,

		Vec<crate::ServiceGraph::Model::Service>,

	>,

	ImportsByModule:&'a std::collections::BTreeMap<
		String,

		std::collections::BTreeMap<
			String,

			crate::ServiceGraph::Model::ImportBinding,

		>,

	>,

	RefinedByModule:&'a std::collections::BTreeMap<
		String,

		std::collections::BTreeMap<String, String>,

	>,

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
