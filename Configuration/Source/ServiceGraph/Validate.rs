//! # ServiceGraph::Validate: run every static service-graph check
//!
//! ## Contract
//!
//! - `Fn(Root, Options) -> Result<Result::Struct, String>`: read the facts,
//!   build the workbench DI graph, bag graph and Tauri state graph, analyze the
//!   graph, and return named findings (errors fail the gate; warnings are
//!   advisory) plus summary counts and the reusable structures.
//! - Errors: a Sky/Wind `__CEL_SERVICES__` read the accessor never populates; a
//!   `Resolve()` exposed service with no registrant; a `registerSingleton`
//!   decorator that resolves to no service fact; a `State<T>` consumer type
//!   with no derived `.manage()` provider.
//! - Warnings: bag reads not declared in `CelServicesProbe` and declared keys
//!   the accessor never populates; zero-dependent services (prune candidates);
//!   duplicate service ids/symbols; consumed services with only dynamic
//!   registrations; multi-module registrants; unread accessor keys; `.manage()`
//!   providers whose type is not derivable; the impact of Rest's
//!   `Disable::Witness` modules.
//! - `MUST` return every finding instead of stopping at the first failure.
//!
//! ## Limits
//!
//! - Returns `Err` only when an input cannot be read/parsed; findings are data.
//! - Does not decide the process exit code; the CLI and gate map error findings
//!   to a refusal.

/// Run every static service-graph check.
///
/// # Errors
///
/// Returns an error when a fact, source or Mountain Rust file cannot be read
/// or parsed.
pub fn Fn(
	Root:&std::path::Path,

	Options:&crate::ServiceGraph::Options::Struct,
) -> Result<crate::ServiceGraph::Result::Struct, String> {

	let Graph = crate::ServiceGraph::BuildWorkbenchGraph::Fn(Root, Options)?;

	let Analysis = crate::ServiceGraph::AnalyzeWorkbenchGraph::Fn(&Graph);

	let Bag = crate::ServiceGraph::BuildBagGraph::Fn(Root, &Graph, Options)?;

	let Tauri = crate::ServiceGraph::BuildTauriStateGraph::Fn(Root, Options)?;

	let mut Findings:Vec<crate::ServiceGraph::Model::Finding> = Vec::new();

	for Key in &Bag.UnpopulatedReads {
		Error(
			&mut Findings,

			"bag-unpopulated-read",

			format!(
				"__CEL_SERVICES__.{Key} is read by {} but CELExposeAccessor never populates it",

				Readers(&Bag, Key)
			),
		);
	}

	for Key in &Bag.UndeclaredReads {
		Warn(
			&mut Findings,

			"bag-undeclared-read",

			format!(
				"__CEL_SERVICES__.{Key} is read by {} but is not declared in CelServicesProbe; add it to the authored Services manifest and regenerate",

				Readers(&Bag, Key)
			),
		);
	}

	for Key in &Bag.DeclaredNotPopulated {
		Warn(
			&mut Findings,

			"bag-declared-not-populated",

			format!(
				"CelServicesProbe declares {Key} but CELExposeAccessor never populates it"
			),
		);
	}

	for Exposed in &Bag.Exposed {
		if Exposed.registered {
			continue;
		}

		let Message = match &Exposed.service {
			None => {
				format!(
					"CELExposeAccessor resolves {} which matches no service fact",

					Exposed.symbol
				)
			},

			Some(Service) => {
				format!(
					"CELExposeAccessor exposes {} ({Service}) but no registerSingleton / collection.set registrant provides it",

					Exposed.symbol
				)
			},
		};

		Error(&mut Findings, "di-exposed-service-unregistered", Message);
	}

	for Call in &Graph.Unresolved {
		Error(
			&mut Findings,

			"di-unresolved-registration",

			format!(
				"{}({}, {}) in {} resolves to no service fact",

				Call.kind, Call.symbol, Call.implementation, Call.module
			),
		);
	}

	for Missing in &Tauri.MissingProviders {
		Error(
			&mut Findings,

			"tauri-unmanaged-state",

			format!(
				"State<'_, {}> is consumed by {} but no derived .manage() provider registers {}",

				Missing.Type,

				Missing.files.join(", "),

				Missing.Type
			),
		);
	}

	for Unresolved in &Tauri.UnresolvedProviders {
		Warn(
			&mut Findings,

			"tauri-unresolved-provider",

			format!(
				".manage({}) in {} has no type derivable from the Rust source; a State<T> consumer of that type would fail the gate",

				Unresolved.expression, Unresolved.file
			),
		);
	}

	for Service in &Analysis.Unused {
		let Registrations = match Service.registrations.is_empty() {
			true => String::from("no registrant"),

			false => {
				Service
					.registrations
					.iter()
					.map(|Registration| {
						format!(
							"{} by {}",

							Registration.mode, Registration.registrant
						)
					})
					.collect::<Vec<_>>()
					.join("; ")
			},
		};

		Warn(
			&mut Findings,

			"di-unused-service",

			format!(
				"{} ({}, side={}) has 0 dependents; {Registrations}",

				Service.id, Service.module, Service.side
			),
		);
	}

	for Duplicate in &Analysis.DuplicateIDs {
		Warn(
			&mut Findings,

			"di-duplicate-service-id",

			format!(
				"service id {} is declared in {}",

				Duplicate.value,

				Duplicate
					.modules
					.iter()
					.map(|Module| {
						format!("{} (side={})", Module.module, Module.side)
					})
					.collect::<Vec<_>>()
					.join(", ")
			),
		);
	}

	for Duplicate in &Analysis.DuplicateSymbols {
		Warn(
			&mut Findings,

			"di-duplicate-symbol",

			format!(
				"decorator symbol {} is declared in {}",

				Duplicate.value,

				Duplicate
					.modules
					.iter()
					.map(|Module| {
						format!("{} (side={})", Module.module, Module.side)
					})
					.collect::<Vec<_>>()
					.join(", ")
			),
		);
	}

	if !Analysis.DynamicOnly.is_empty() {
		Warn(
			&mut Findings,

			"di-dynamic-only-registration",

			format!(
				"{} consumed services have no statically resolved registrant: {}",

				Analysis.DynamicOnly.len(),

				Analysis
					.DynamicOnly
					.iter()
					.map(|Service| Service.id.clone())
					.collect::<Vec<_>>()
					.join(", ")
			),
		);
	}

	if !Analysis.MultiRegistrant.is_empty() {
		Warn(
			&mut Findings,

			"di-multi-registrant",

			format!(
				"{} services are registered by more than one module (entry/standalone overrides included)",

				Analysis.MultiRegistrant.len()
			),
		);
	}

	if !Bag.UnreadAccessorKeys.is_empty() {
		Warn(
			&mut Findings,

			"bag-unread-accessor-key",

			format!(
				"{} of {} accessor keys are not read from __CEL_SERVICES__ by Sky/Wind source (classes, aliases and external consumers included)",

				Bag.UnreadAccessorKeys.len(),

				Bag.AccessorKeys.len()
			),
		);
	}

	if Options.Witness {
		let WitnessModules:Vec<String> =
			crate::ServiceGraph::DisableWitnessModules::Const
				.iter()
				.map(|Each| Each.to_string())
				.collect();

		for Entry in
			crate::ServiceGraph::DisabledImpact::Fn(&Graph, &WitnessModules)

		{
			let Preview = Entry
				.consumersOutside
				.iter()
				.take(4)
				.cloned()
				.collect::<Vec<_>>()
				.join(", ");

			let Suffix = match Entry.consumersOutside.len() > 4 {
				true => ", ...",

				false => "",
			};

			Warn(
				&mut Findings,

				"di-witness-disable-impact",

				format!(
					"disabling the Disable::Witness modules would leave {} without registrant while {} outside modules still consume it: {Preview}{Suffix}",

					Entry.service,

					Entry.consumersOutside.len()
				),
			);
		}
	}

	let UniqueServiceIDs:std::collections::BTreeSet<&String> =
		Graph.Services.iter().map(|Service| &Service.ID).collect();

	let ExposedRegistered =
		Bag.Exposed.iter().filter(|Entry| Entry.registered).count();

	let DerivedManagedTypes:std::collections::BTreeSet<&String> = Tauri
		.Providers
		.iter()
		.filter_map(|Provider| Provider.Type.as_ref())
		.collect();

	let StateConsumerFiles:std::collections::BTreeSet<&String> =
		Tauri.Consumers.values().flat_map(|Files| Files.iter()).collect();

	let Summary = crate::ServiceGraph::Summary::Struct {
		facts:crate::ServiceGraph::Summary::FactsSummary {
			services:Graph.Services.len(),

			uniqueServiceIDs:UniqueServiceIDs.len(),

			consumers:Graph.Consumers.len(),
		},

		workbench:crate::ServiceGraph::Summary::WorkbenchSummary {
			files:Graph.ImportsByModule.len(),

			registrations:Graph.Registrations.len(),

			registerSingleton:Graph
				.Registrations
				.iter()
				.filter(|Registration| Registration.kind == "registerSingleton")
				.count(),

			collectionSet:Graph
				.Registrations
				.iter()
				.filter(|Registration| Registration.kind == "collection.set")
				.count(),

			distinctRegistered:Graph.RegistrantsByID.len(),

			unresolved:Graph.Unresolved.len(),

			dynamic:Graph.Dynamic.len(),

			exposedResolved:Bag.Exposed.len(),

			exposedRegistered:ExposedRegistered,

			exposedUnregistered:Bag.Exposed.len() - ExposedRegistered,

			unused:Analysis.Unused.len(),

			unusedRegistered:Analysis
				.Unused
				.iter()
				.filter(|Service| !Service.registrations.is_empty())
				.count(),

			dynamicOnly:Analysis.DynamicOnly.len(),

			duplicateIDs:Analysis.DuplicateIDs.len(),

			duplicateSymbols:Analysis.DuplicateSymbols.len(),

			multiRegistrant:Analysis.MultiRegistrant.len(),
		},

		bag:crate::ServiceGraph::Summary::BagSummary {
			declared:Bag.Declared.len(),

			populated:Bag.AccessorKeys.len(),

			read:Bag.Readers.len(),

			undeclaredReads:Bag.UndeclaredReads.len(),

			unpopulatedReads:Bag.UnpopulatedReads.len(),

			declaredNotPopulated:Bag.DeclaredNotPopulated.len(),

			unreadAccessorKeys:Bag.UnreadAccessorKeys.len(),
		},

		tauri:crate::ServiceGraph::Summary::TauriSummary {
			manageCalls:Tauri.Providers.len(),

			derivedManagedTypes:DerivedManagedTypes.len(),

			stateConsumerTypes:Tauri.Consumers.len(),

			stateConsumerFiles:StateConsumerFiles.len(),

			missingProviders:Tauri.MissingProviders.len(),

			unresolvedProviders:Tauri.UnresolvedProviders.len(),

			managedWithoutConsumers:Tauri.ManagedWithoutConsumers.len(),
		},
	};

	Ok(crate::ServiceGraph::Result::Struct {
		Findings,

		Summary,

		Graph,

		Analysis,

		Bag,

		Tauri,
	})
}

fn Readers(Bag:&crate::ServiceGraph::Bag::Struct, Key:&str) -> String {

	Bag.Readers
		.get(Key)
		.map(|Files| Files.iter().cloned().collect::<Vec<_>>().join(", "))
		.unwrap_or_default()
}

fn Error(
	Findings:&mut Vec<crate::ServiceGraph::Model::Finding>,

	ID:&str,

	Message:String,
) {

	Findings.push(crate::ServiceGraph::Model::Finding {
		id:ID.to_string(),

		severity:String::from("error"),

		message:Message,
	});
}

fn Warn(
	Findings:&mut Vec<crate::ServiceGraph::Model::Finding>,

	ID:&str,

	Message:String,
) {

	Findings.push(crate::ServiceGraph::Model::Finding {
		id:ID.to_string(),

		severity:String::from("warning"),

		message:Message,
	});
}
