//! # ServiceGraph::BuildBagGraph: the `__CEL_SERVICES__` bag graph and findings
//!
//! ## Contract
//!
//! - `Fn(Root, Graph, Options) -> Result<Bag::Struct, String>`: read the
//!   `CelServicesProbe` declaration and the `CELExposeAccessor` source (both
//!   optional), resolve exposed `Resolve()` decorators through the accessor's
//!   imports and the workbench graph, read Sky/Wind readers, and derive the
//!   declared/populated/read drift lists.
//!
//! ## Limits
//!
//! - Missing declaration/accessor files yield empty key sets rather than an
//!   error, so the drift is reported as findings.

/// Build the `__CEL_SERVICES__` bag graph and its findings.
///
/// # Errors
///
/// Returns an error only when a present reader source cannot be read.
pub fn Fn(
	Root:&std::path::Path,

	Graph:&crate::ServiceGraph::Graph::Struct,

	Options:&crate::ServiceGraph::Options::Struct,
) -> Result<crate::ServiceGraph::Bag::Struct, String> {

	let DeclarationPath = Root.join(
		Options
			.BagDeclaration
			.as_deref()
			.unwrap_or(crate::ServiceGraph::Constants::DefaultBagDeclaration),
	);

	let AccessorPath = Root.join(
		Options
			.AccessorSource
			.as_deref()
			.unwrap_or(crate::ServiceGraph::Constants::DefaultAccessorSource),
	);

	let DeclaredKeys = match std::fs::read_to_string(&DeclarationPath) {
		Ok(Text) => crate::ServiceGraph::ParseBagDeclaration::Fn(&Text),

		Err(_) => Vec::new(),
	};

	let AccessorText =
		std::fs::read_to_string(&AccessorPath).unwrap_or_default();

	let Declared:std::collections::BTreeSet<String> =
		DeclaredKeys.into_iter().collect();

	let AccessorKeys:std::collections::BTreeSet<String> =
		crate::ServiceGraph::ParseAccessorBagKeys::Fn(&AccessorText)
			.into_iter()
			.collect();

	let Directories:Vec<String> = match &Options.ReaderDirectories {
		Some(Directories) => Directories.clone(),

		None => {
			crate::ServiceGraph::Constants::DefaultBagReaderDirectories
				.iter()
				.map(|Each| Each.to_string())
				.collect()
		},
	};

	let Readers = crate::ServiceGraph::ReadBagReaders::Fn(Root, &Directories);

	let AccessorImports = crate::ServiceGraph::ParseImports::Fn(&AccessorText);

	let mut ImportsByModule = std::collections::BTreeMap::new();

	ImportsByModule.insert(
		String::from(crate::ServiceGraph::Constants::DefaultAccessorModule),

		AccessorImports,
	);

	for (Module, Imports) in &Graph.ImportsByModule {
		ImportsByModule.insert(Module.clone(), Imports.clone());
	}

	let VsRootText = Graph.VsRoot.to_string_lossy().to_string();

	let Resolver = crate::ServiceGraph::CreateDecoratorResolver::Fn(
		&Graph.ByModule,

		&Graph.BySymbol,

		&ImportsByModule,

		&Graph.RefinedByModule,

		&VsRootText,
	);

	let Exposed = crate::ServiceGraph::ParseAccessorResolves::Fn(&AccessorText)
		.into_iter()
		.map(|Symbol| {
			let Service = Resolver.ResolveIn(
				crate::ServiceGraph::Constants::DefaultAccessorModule,

				&Symbol,
			);

			match Service {
				Some(Service) => {
					let Registered =
						Graph.RegistrantsByID.contains_key(&Service.ID);

					crate::ServiceGraph::Model::Exposed {
						symbol:Symbol,

						service:Some(Service.ID),

						module:Some(Service.Module),

						side:Some(Service.Side),

						registered:Registered,
					}
				},

				None => {
					crate::ServiceGraph::Model::Exposed {
						symbol:Symbol,

						service:None,

						module:None,

						side:None,

						registered:false,
					}
				},
			}
		})
		.collect();

	let ReadKeys:Vec<String> = Readers.keys().cloned().collect();

	let UndeclaredReads = ReadKeys
		.iter()
		.filter(|Key| !Declared.contains(*Key))
		.cloned()
		.collect();

	let UnpopulatedReads = ReadKeys
		.iter()
		.filter(|Key| !AccessorKeys.contains(*Key))
		.cloned()
		.collect();

	let DeclaredNotPopulated = Declared
		.iter()
		.filter(|Key| !AccessorKeys.contains(*Key))
		.cloned()
		.collect();

	let UnreadAccessorKeys = AccessorKeys
		.iter()
		.filter(|Key| !Readers.contains_key(*Key))
		.cloned()
		.collect();

	let UnusedDeclared = Declared
		.iter()
		.filter(|Key| !Readers.contains_key(*Key))
		.cloned()
		.collect();

	Ok(crate::ServiceGraph::Bag::Struct {
		Declared,

		AccessorKeys,

		Readers,

		Exposed,

		UndeclaredReads,

		UnpopulatedReads,

		DeclaredNotPopulated,

		UnreadAccessorKeys,

		UnusedDeclared,
	})
}
