//! # ServiceGraph::BuildWorkbenchGraph: workbench DI graph from vendored sources and facts
//!
//! ## Contract
//!
//! - `Fn(Root, Options) -> Result<Graph::Struct, String>`: read the Rest
//!   service facts, walk `vs/**/*.ts` below the editor source root, parse each
//!   module once through `ParseFile::Fn`, build import/refined maps, and
//!   resolve every registration call through `CreateDecoratorResolver::Fn`.
//!   Calls whose first argument is neither a known decorator (`I[A-Z]...` or in
//!   the fact symbols) nor locally resolvable are recorded as `Dynamic`;
//!   decorator-like unresolved calls are recorded as `Unresolved`.
//! - `MUST NOT` treat a `.test.ts` module as a registrant.
//!
//! ## Limits
//!
//! - Files that cannot be read are skipped; parse diagnostics do not stop the
//!   AST walk.
//! - The module prefilter (`registerSingleton` or `.set(` present in the text)
//!   mirrors the retired scanner so a file with only `registerInstance` is not
//!   scanned.

/// Build the workbench DI graph.
///
/// # Errors
///
/// Returns an error when the service facts cannot be read.
pub fn Fn(
	Root:&std::path::Path,

	Options:&crate::ServiceGraph::Options::Struct,
) -> Result<crate::ServiceGraph::Graph::Struct, String> {

	let VsRoot = Root.join(
		Options
			.EditorSource
			.as_deref()
			.unwrap_or(crate::ServiceGraph::Constants::DefaultEditorSource),
	);

	let (Services, Consumers) = crate::ServiceGraph::Facts::Fn(Root)?;

	let mut ByModule:std::collections::BTreeMap<
		String,

		Vec<crate::ServiceGraph::Model::Service>,

	> = std::collections::BTreeMap::new();

	let mut BySymbol:std::collections::BTreeMap<
		String,

		Vec<crate::ServiceGraph::Model::Service>,

	> = std::collections::BTreeMap::new();

	for Service in &Services {
		ByModule
			.entry(Service.Module.clone())
			.or_default()
			.push(Service.clone());

		BySymbol
			.entry(Service.Symbol.clone())
			.or_default()
			.push(Service.clone());
	}

	let Files =
		crate::ServiceGraph::WalkFiles::Fn(&VsRoot.join("vs"), &[".ts"]);

	let mut ParsedFiles:Vec<(String, crate::ServiceGraph::ParseFile::Parsed)> =
		Vec::new();

	let mut ImportsByModule:std::collections::BTreeMap<
		String,

		std::collections::BTreeMap<
			String,

			crate::ServiceGraph::Model::ImportBinding,

		>,

	> = std::collections::BTreeMap::new();

	let mut RefinedByModule:std::collections::BTreeMap<
		String,

		std::collections::BTreeMap<String, String>,

	> = std::collections::BTreeMap::new();

	for File in &Files {
		let Ok(Text) = std::fs::read_to_string(File) else {
			continue;
		};

		let Module =
			Hosted::Path::Relative::Fn(&VsRoot, File).unwrap_or_default();

		let Parsed = crate::ServiceGraph::ParseFile::Fn(&Text, &Module);

		ImportsByModule.insert(Module.clone(), Parsed.Imports.clone());

		if !Parsed.Refined.is_empty() {
			RefinedByModule.insert(Module.clone(), Parsed.Refined.clone());
		}

		ParsedFiles.push((Module, Parsed));
	}

	let VsRootText = VsRoot.to_string_lossy().to_string();

	let Resolver = crate::ServiceGraph::CreateDecoratorResolver::Fn(
		&ByModule,

		&BySymbol,

		&ImportsByModule,

		&RefinedByModule,

		&VsRootText,
	);

	let mut Registrations = Vec::new();

	let mut Unresolved = Vec::new();

	let mut Dynamic = Vec::new();

	for (Module, Parsed) in &ParsedFiles {
		if Module.ends_with(".test.ts") || !Parsed.HasRegistrationMarkers {
			continue;
		}

		for Call in &Parsed.Calls {
			match Resolver.ResolveIn(Module, &Call.symbol) {
				Some(Target) => {
					Registrations.push(
						crate::ServiceGraph::Model::Registration {
							kind:String::from("registerSingleton"),

							service:Target.ID,

							symbol:Target.Symbol,

							module:Target.Module,

							side:Target.Side,

							registrant:Module.clone(),

							implementation:Call.implementation.clone(),

							mode:Call.mode.clone(),
						},
					);
				},

				None => {
					let Bytes = Call.symbol.as_bytes();

					let LooksLikeDecorator = (Bytes.len() >= 2
						&& Bytes[0] == b'I'
						&& Bytes[1].is_ascii_uppercase())

						|| BySymbol.contains_key(&Call.symbol);

					if LooksLikeDecorator {
						Unresolved.push(
							crate::ServiceGraph::Model::Unresolved {
								kind:String::from("registerSingleton"),

								module:Module.clone(),

								symbol:Call.symbol.clone(),

								implementation:Call.implementation.clone(),

								mode:Call.mode.clone(),
							},
						);
					} else {
						Dynamic.push(crate::ServiceGraph::Model::Dynamic {
							kind:String::from("registerSingleton"),

							module:Module.clone(),

							symbol:Call.symbol.clone(),

							implementation:Call.implementation.clone(),

							mode:Call.mode.clone(),

							reason:String::from(
								"service identifier forwarded as a function parameter",
							),
						});
					}
				},
			}
		}

		for Call in &Parsed.Sets {
			let Some(Target) = Resolver.ResolveIn(Module, &Call.symbol) else {
				continue;
			};

			Registrations.push(crate::ServiceGraph::Model::Registration {
				kind:String::from("collection.set"),

				service:Target.ID,

				symbol:Target.Symbol,

				module:Target.Module,

				side:Target.Side,

				registrant:Module.clone(),

				implementation:Call.implementation.clone(),

				mode:String::from("Instance"),
			});
		}
	}

	let mut RegistrantsByID:std::collections::BTreeMap<
		String,

		Vec<crate::ServiceGraph::Model::Registration>,

	> = std::collections::BTreeMap::new();

	for Registration in &Registrations {
		RegistrantsByID
			.entry(Registration.service.clone())
			.or_default()
			.push(Registration.clone());
	}

	Ok(crate::ServiceGraph::Graph::Struct {
		Root:Root.to_path_buf(),

		VsRoot,

		Services,

		Consumers,

		ByModule,

		BySymbol,

		ImportsByModule,

		RefinedByModule,

		Registrations,

		RegistrantsByID,

		Unresolved,

		Dynamic,
	})
}
