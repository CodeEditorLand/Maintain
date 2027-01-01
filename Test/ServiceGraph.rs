//! # LibraryMaintain::Test::ServiceGraph: static service-graph parsers, resolver, bag, Tauri and profiles
//!
//! ## Contract
//!
//! - `Register_Singleton_*`: plain modes, `new SyncDescriptor` modes, generic
//!   calls and dynamic helpers are parsed through OXC; a function definition is
//!   not a call.
//! - `Collection_Sets_And_Register_Instance`: `serviceCollection.set` (also
//!   member-prefixed receivers) and `registerInstance` are extracted.
//! - `Refined_Decorators_Resolve_Across_Modules`: imports, `.js` -> `.ts`
//!   targets and cross-module `refineServiceDecorator` aliases resolve to the
//!   service fact.
//! - `Bag_*` / `Accessor_*`: `CelServicesProbe` top-level keys, accessor bag
//!   keys and `Resolve()` decorators are read through OXC without nested
//!   literals, comments or `readonly` declarations.
//! - `Disabled_Impact_*`, `Profile_Reachability_*`: registrant/consumer impact
//!   and per-profile prune candidates.
//! - `State_Consumers_*`, `Manage_Calls_*`, `Rust_Aliases_*`,
//!   `Tauri_Managed_State_*`: Rust parsing through `syn` keeps nested generics
//!   and derives managed types from the source itself.
//! - `Validate_Land_Root_Reports_Summary`: the full analysis runs on the
//!   repository and produces the report keys.
//! - `MUST` fail on any wrong row, unresolved alias, missing provider or
//!   malformed fixture.
//!
//! ## Limits
//!
//! - No repository file is written; the Tauri fixture lives in a temp
//!   directory. The full analysis reads the committed tree and is the only slow
//!   case.
//! - No Node process is started; every case calls the Rust library directly.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use ::ServiceGraph;

fn Make_Service(
	ID: &str,
	Symbol: &str,
	Module: &str,
	Side: &str,
	Dependents: usize,
) -> ServiceGraph::Model::Service {
	ServiceGraph::Model::Service {
		ID: ID.to_string(),

		Symbol: Symbol.to_string(),

		Type: Symbol.to_string(),

		Module: Module.to_string(),

		Line: Some(1),

		SourceSHA256: None,

		Side: Side.to_string(),

		Dependents,

		Resolution: ServiceGraph::Model::Resolution {
			Mechanism: String::from("createDecorator"),

			Module: Module.to_string(),

			Key: String::from("ID"),

			Evidence: String::from("createDecorator('...')"),
		},

		Derivation: String::from("oxc:createDecorator"),
	}
}

fn Empty_Graph() -> ServiceGraph::Graph::ServiceGraphGraphRow {
	ServiceGraph::Graph::ServiceGraphGraphRow {
		Root: std::path::PathBuf::from("."),

		VsRoot: std::path::PathBuf::from("."),

		Services: Vec::new(),

		Consumers: Vec::new(),

		ByModule: BBTreeMap::new(),

		BySymbol: BBTreeMap::new(),

		ImportsByModule: BBTreeMap::new(),

		RefinedByModule: BBTreeMap::new(),

		Registrations: Vec::new(),

		RegistrantsByID: BBTreeMap::new(),

		Unresolved: Vec::new(),

		Dynamic: Vec::new(),
	}
}

fn Empty_Summary() -> ServiceGraph::Summary::ServiceGraphSummaryRow {
	ServiceGraph::Summary::ServiceGraphSummaryRow {
		facts: ServiceGraph::Summary::FactsSummary {
			services: 0,
			uniqueServiceIDs: 0,
			consumers: 0,
		},

		workbench: ServiceGraph::Summary::WorkbenchSummary {
			files: 0,
			registrations: 0,
			registerSingleton: 0,
			collectionSet: 0,
			distinctRegistered: 0,
			unresolved: 0,
			dynamic: 0,
			exposedResolved: 0,
			exposedRegistered: 0,
			exposedUnregistered: 0,
			unused: 0,
			unusedRegistered: 0,
			dynamicOnly: 0,
			duplicateIDs: 0,
			duplicateSymbols: 0,
			multiRegistrant: 0,
		},

		bag: ServiceGraph::Summary::BagSummary {
			declared: 0,
			populated: 0,
			read: 0,
			undeclaredReads: 0,
			unpopulatedReads: 0,
			declaredNotPopulated: 0,
			unreadAccessorKeys: 0,
		},

		tauri: ServiceGraph::Summary::TauriSummary {
			manageCalls: 0,
			derivedManagedTypes: 0,
			stateConsumerTypes: 0,
			stateConsumerFiles: 0,
			missingProviders: 0,
			unresolvedProviders: 0,
			managedWithoutConsumers: 0,
		},
	}
}

fn Result_With(
	Analysis: ServiceGraph::Analysis::ServiceGraphAnalysis,
	Graph: ServiceGraph::Graph::ServiceGraphGraphRow,
) -> ServiceGraph::Result::ServiceGraphResultRow {
	ServiceGraph::Result::ServiceGraphResultRow {
		Findings: Vec::new(),

		Summary: Empty_Summary(),

		Graph,

		Analysis,

		Bag: ServiceGraph::Bag::ServiceGraphBag {
			Declared: BBTreeSet::new(),
			AccessorKeys: BBTreeSet::new(),
			Readers: BBTreeMap::new(),
			Exposed: Vec::new(),
			UndeclaredReads: Vec::new(),
			UnpopulatedReads: Vec::new(),
			DeclaredNotPopulated: Vec::new(),
			UnreadAccessorKeys: Vec::new(),
			UnusedDeclared: Vec::new(),
		},

		Tauri: ServiceGraph::Tauri::ServiceGraphTauri {
			Consumers: BBTreeMap::new(),
			Providers: Vec::new(),
			MissingProviders: Vec::new(),
			UnresolvedProviders: Vec::new(),
			ManagedWithoutConsumers: Vec::new(),
		},
	}
}

#[test]
fn Register_Singleton_Plain_Delayed() {
	assert_eq!(
		ServiceGraph::ParseRegisterSingletonCalls::Fn(
			"registerSingleton(IFoo, Foo, InstantiationType.Delayed);"
		),
		vec![ServiceGraph::Model::Call {
			symbol: String::from("IFoo"),
			implementation: String::from("Foo"),
			mode: String::from("Delayed"),
		}]
	);
}

#[test]
fn Register_Singleton_Sync_Descriptor_Modes() {
	assert_eq!(
		ServiceGraph::ParseRegisterSingletonCalls::Fn(
			"registerSingleton(IEditorService, new SyncDescriptor(EditorService, [undefined], false));"
		),
		vec![ServiceGraph::Model::Call {
			symbol: String::from("IEditorService"),
			implementation: String::from("SyncDescriptor(EditorService)"),
			mode: String::from("Eager"),
		}]
	);

	assert_eq!(
		ServiceGraph::ParseRegisterSingletonCalls::Fn(
			"registerSingleton(IRemote, new SyncDescriptor(RemoteStub, [channel], true));"
		),
		vec![ServiceGraph::Model::Call {
			symbol: String::from("IRemote"),
			implementation: String::from("SyncDescriptor(RemoteStub)"),
			mode: String::from("Delayed"),
		}]
	);

	assert_eq!(
		ServiceGraph::ParseRegisterSingletonCalls::Fn(
			"registerSingleton(IThing, new SyncDescriptor(Thing));"
		),
		vec![ServiceGraph::Model::Call {
			symbol: String::from("IThing"),
			implementation: String::from("SyncDescriptor(Thing)"),
			mode: String::from("Eager"),
		}]
	);
}

#[test]
fn Register_Singleton_Generic_And_Dynamic_Helper() {
	assert_eq!(
		ServiceGraph::ParseRegisterSingletonCalls::Fn(
			"registerSingleton<IFoo>(IFoo, Foo, InstantiationType.Eager);"
		),
		vec![ServiceGraph::Model::Call {
			symbol: String::from("IFoo"),
			implementation: String::from("Foo"),
			mode: String::from("Eager"),
		}]
	);

	assert_eq!(
		ServiceGraph::ParseRegisterSingletonCalls::Fn(
			"registerSingleton(id, ctor, supportsDelayedInstantiation);"
		),
		vec![ServiceGraph::Model::Call {
			symbol: String::from("id"),
			implementation: String::from("ctor"),
			mode: String::from("Other"),
		}]
	);
}

#[test]
fn Register_Singleton_Function_Definition_Is_Not_A_Call() {
	assert!(
		ServiceGraph::ParseRegisterSingletonCalls::Fn(
			"export function registerSingleton<T>(id: ServiceIdentifier<T>, ctor: any, supportsDelayedInstantiation: boolean): void {}"
		)
		.is_empty()
	);
}

#[test]
fn Collection_Sets_And_Register_Instance() {
	assert_eq!(
		ServiceGraph::ParseCollectionSets::Fn(
			"serviceCollection.set(IFoo, Foo);\n\
		 options.services.set(IBar, { value: 1 });\n\
		 this.collection.set(IBaz, value);\n\
		 registerInstance(IQuux, instance);",
		),
		vec![
			ServiceGraph::Model::CollectionCall {
				symbol: String::from("IFoo"),
				implementation: String::from("Foo"),
			},
			ServiceGraph::Model::CollectionCall {
				symbol: String::from("IBar"),
				implementation: String::from("{ value: 1 }"),
			},
			ServiceGraph::Model::CollectionCall {
				symbol: String::from("IBaz"),
				implementation: String::from("value"),
			},
			ServiceGraph::Model::CollectionCall {
				symbol: String::from("IQuux"),
				implementation: String::from("(instance)"),
			},
		]
	);
}

#[test]
fn Refined_Decorators_Resolve_Across_Modules() {

	let ThemeModule = "vs/platform/theme/common/themeService.ts";

	let CommonModule =
		"vs/workbench/services/themes/common/workbenchThemeService.ts";

	let BrowserModule =
		"vs/workbench/services/themes/browser/workbenchThemeService.ts";

	let ThemeService =
		Make_Service("themeService", "IThemeService", ThemeModule, "both", 338);

	let mut ByModule: BBTreeMap<String, Vec<ServiceGraph::Model::Service>> =
		BBTreeMap::new();

	ByModule.insert(ThemeModule.to_string(), vec![ThemeService.clone()]);

	let mut BySymbol: BBTreeMap<String, Vec<ServiceGraph::Model::Service>> =
		BBTreeMap::new();

	BySymbol.insert("IThemeService".to_string(), vec![ThemeService]);

	let mut ImportsByModule: BBTreeMap<
		String,

		BBTreeMap<String, ServiceGraph::Model::ImportBinding>,

	> = BBTreeMap::new();

	ImportsByModule.insert(
		CommonModule.to_string(),

		ServiceGraph::ParseImports::Fn(
			"import { IThemeService } from \"../../../../platform/theme/common/themeService.js\";",
		),
	);

	ImportsByModule.insert(
		BrowserModule.to_string(),

		ServiceGraph::ParseImports::Fn(
			"import { IWorkbenchThemeService } from \"../common/workbenchThemeService.js\";",
		),
	);

	let mut RefinedByModule: BBTreeMap<String, BBTreeMap<String, String>> =
		BBTreeMap::new();

	RefinedByModule.insert(
		CommonModule.to_string(),

		ServiceGraph::ParseRefinedDecorators::Fn("import { refineServiceDecorator } from \"../../../../platform/instantiation/common/instantiation.js\";\n\
		import { IThemeService } from \"../../../../platform/theme/common/themeService.js\";\n\
		export const IWorkbenchThemeService = refineServiceDecorator<IThemeService, IWorkbenchThemeService>(IThemeService);"),
	);

	assert_eq!(
		RefinedByModule
			.get(CommonModule)
			.expect("common module is indexed")
			.get("IWorkbenchThemeService")
			.expect("refined alias exists"),

		"IThemeService"
	);

	assert_eq!(
		ServiceGraph::CreateDecoratorResolver::Fn(
			&ByModule,

			&BySymbol,

			&ImportsByModule,

			&RefinedByModule,

			"/repo/vs",
		)
		.ResolveIn(BrowserModule, "IWorkbenchThemeService")
		.expect("alias resolves across modules")
		.ID,

		"themeService"
	);
}

#[test]
fn Bag_Declaration_Reads_Top_Level_Keys() {

	let Text = [
		"interface CelServicesProbe {",

		"\tNotification?: {",

		"\t\tnotify?: (Options: unknown) => void;",

		"\t\tinner?: string;",

		"\t};",

		"\tQuickInputService?: CelServicesProbe[\"QuickInput\"];",

		"\treadonly File?: Record<string, unknown>;",

		"}",

		"",

		"interface Other {",

		"\tOtherKey?: string;",

		"}",
	]
	.join("\n");

	assert_eq!(
		ServiceGraph::ParseBagDeclaration::Fn(&Text),

		vec!["Notification", "QuickInputService"]
	);
}

#[test]
fn Accessor_Bag_Keys_Skips_Nested_Literals_Strings_And_Comments() {

	let Text = [
		"globalThis.__CEL_SERVICES__ = {",

		"\tActivity: Resolve(InstantiationService, IActivityService),",

		"\t// Commented: NotAKey,",

		"\tApplyTestCoverage: (Run, TaskID) => {",

		"\t\tconst Nested = { Inner: 1 };",

		"\t\treturn `${Nested.Inner}`;",

		"\t},",

		"\tFile: (() => { return null; })(),",

		"\tQuickInput,",

		"};",
	]
	.join("\n");

	let mut Keys = ServiceGraph::ParseAccessorBagKeys::Fn(&Text);

	Keys.sort();

	assert_eq!(
		Keys,

		vec!["Activity", "ApplyTestCoverage", "File", "QuickInput"]
	);
}

#[test]
fn Accessor_Bag_Keys_Recognizes_Object_Literal_Getters() {

	let Text = [
		"globalThis.__CEL_SERVICES__ = {",

		"\tActivity: Resolve(InstantiationService, IActivityService),",

		"\tget MainThreadLanguages() {",

		"\t\treturn CreateMainThreadLanguagesDelegate(InstantiationService);",

		"\t},",

		"\tMethod() {",

		"\t\treturn 1;",

		"\t},",

		"\tset Writable(Value) {",

		"\t\tthis._value = Value;",

		"\t},",

		"\t...Spread,",

		"};",
	]
	.join("\n");

	let mut Keys = ServiceGraph::ParseAccessorBagKeys::Fn(&Text);

	Keys.sort();

	assert_eq!(Keys, vec!["Activity", "MainThreadLanguages"]);
}

#[test]
fn Accessor_Resolves_List_Distinct_Decorators() {

	assert_eq!(
		ServiceGraph::ParseAccessorResolves::Fn(
			"Resolve(InstantiationService, IFileService); Resolve( InstantiationService, IFileService ); Resolve(InstantiationService, IProductService,);"
		),

		vec!["IFileService", "IProductService"]
	);
}

#[test]
fn Disabled_Impact_Reports_Service_Left_Without_Registrant() {

	let mut Graph = Empty_Graph();

	Graph.Registrations = vec![
		ServiceGraph::Model::Registration {
			kind: String::from("registerSingleton"),

			service: String::from("workbenchIssueService"),

			symbol: String::from("IWorkbenchIssueService"),

			module: String::from("issue.ts"),

			side: String::from("browser"),

			registrant: String::from(
				"vs/workbench/contrib/issue/browser/issue.contribution.ts",
			),

			implementation: String::from("WorkbenchIssueService"),

			mode: String::from("Delayed"),
		},

		ServiceGraph::Model::Registration {
			kind: String::from("registerSingleton"),

			service: String::from("sharedService"),

			symbol: String::from("ISharedService"),

			module: String::from("shared.ts"),

			side: String::from("both"),

			registrant: String::from(
				"vs/workbench/contrib/issue/browser/issue.contribution.ts",
			),

			implementation: String::from("SharedService"),

			mode: String::from("Delayed"),
		},

		ServiceGraph::Model::Registration {
			kind: String::from("registerSingleton"),

			service: String::from("sharedService"),

			symbol: String::from("ISharedService"),

			module: String::from("shared.ts"),

			side: String::from("both"),

			registrant: String::from("vs/workbench/services/shared.ts"),

			implementation: String::from("SharedService"),

			mode: String::from("Delayed"),
		},

		ServiceGraph::Model::Registration {
			kind: String::from("registerSingleton"),

			service: String::from("localOnlyService"),

			symbol: String::from("ILocalOnlyService"),

			module: String::from("update.ts"),

			side: String::from("browser"),

			registrant: String::from(
				"vs/workbench/contrib/update/browser/update.contribution.ts",
			),

			implementation: String::from("LocalOnlyService"),

			mode: String::from("Delayed"),
		},
	];

	Graph.RegistrantsByID.insert(
		String::from("workbenchIssueService"),

		vec![Graph.Registrations[0].clone()],
	);

	Graph.RegistrantsByID.insert(
		String::from("sharedService"),

		vec![Graph.Registrations[1].clone(), Graph.Registrations[2].clone()],
	);

	Graph.RegistrantsByID.insert(
		String::from("localOnlyService"),

		vec![Graph.Registrations[3].clone()],
	);

	Graph.Consumers = vec![
		ServiceGraph::Model::Consumer {
			Service: String::from(
				"workbenchIssueService@vs/workbench/contrib/issue/common/issue.ts",
			),

			Symbol: String::from("IWorkbenchIssueService"),

			Module: String::from(
				"vs/workbench/contrib/extensions/browser/extensionsActions.ts",
			),

			Context: String::from("browser/common"),
		},

		ServiceGraph::Model::Consumer {
			Service: String::from(
				"workbenchIssueService@vs/workbench/contrib/issue/common/issue.ts",
			),

			Symbol: String::from("IWorkbenchIssueService"),

			Module: String::from(
				"vs/workbench/contrib/issue/browser/issue.contribution.ts",
			),

			Context: String::from("browser/common"),
		},

		ServiceGraph::Model::Consumer {
			Service: String::from(
				"localOnlyService@vs/workbench/contrib/update/browser/update.ts",
			),

			Symbol: String::from("ILocalOnlyService"),

			Module: String::from(
				"vs/workbench/contrib/update/browser/update.contribution.ts",
			),

			Context: String::from("browser/common"),
		},
	];

	assert_eq!(
		ServiceGraph::DisabledImpact::Fn(
			&Graph,

			&[
				String::from(
					"workbench/contrib/issue/browser/issue.contribution.js",
				),

				String::from(
					"workbench/contrib/update/browser/update.contribution.js",
				),
			],
		),

		vec![ServiceGraph::DisabledImpactEntry::ServiceGraphDisabledImpactEntry {
			service:String::from("workbenchIssueService"),

			registrants:vec![String::from(
				"vs/workbench/contrib/issue/browser/issue.contribution.ts"
			)],

			consumersOutside:vec![String::from(
				"vs/workbench/contrib/extensions/browser/extensionsActions.ts"
			)],
		}]
	);
}

#[test]
fn State_Consumers_Keep_Nested_Generic_Types_Whole() {

	let Text = [
		"fn a(state: State<'_, Arc<ApplicationState>>) {}",

		"fn b(port: State<'_, DNSPort>) {}",

		"fn c(state: State<Foo>) {}",

		"fn d() { let value = app.state::<Bar>(); }",
	]
	.join("\n");

	assert_eq!(
		ServiceGraph::ParseStateConsumers::Fn(&Text),

		vec!["Arc<ApplicationState>", "DNSPort", "Foo", "Bar"]
	);
}

#[test]
fn State_Consumers_Skip_Nested_State_Call_And_Comments() {

	let Text = [
		"//! - `State<'_, GhostState>` is documented only.",

		"/* State<'_, OtherGhost> */",

		"fn real(state: State<'_, RealState>) {}",

		"fn nested() { let value = app.state::<Arc<Runtime>>(); }",
	]
	.join("\n");

	assert_eq!(ServiceGraph::ParseStateConsumers::Fn(&Text), vec!["RealState"]);
}

#[test]
fn Manage_Calls_Keep_Nested_Arguments_Whole() {

	let Text = [
		"fn Boot() {",

		"    app.manage(service_registry);",

		"    app_handle.manage(Reporter::Clone::Fn(&ReporterState::Fn(runtime)));",

		"    Builder.manage(Prepared.AppStateArc.clone());",

		"    app.manage(DNSPort::SchemeDNSPort(0));",

		"}",
	]
	.join("\n");

	assert_eq!(
		ServiceGraph::ParseManageCalls::Fn(&Text),

		vec![
			"service_registry",

			"Reporter::Clone::Fn(&ReporterState::Fn(runtime))",

			"Prepared.AppStateArc.clone()",

			"DNSPort::SchemeDNSPort(0)",
		]
	);
}

#[test]
fn Rust_Aliases_And_Type_Names() {

	let Text = [
		"use crate::state::SharedApplicationState::ApplicationStateSharedApplicationState as SharedApplicationState;",

		"use crate::Binary::ServiceRegistry::Struct as ServiceRegistryFn;",

		"pub struct Prepared { pub AppStateArc: SharedApplicationState }",

		"pub enum Mode { A }",

		"pub type Shared = Arc<Mutex<State>>;",
	]
	.join("\n");

	let Aliases = ServiceGraph::ParseRustAliases::Fn(&Text);

	assert_eq!(
		Aliases
			.get("SharedApplicationState")
			.expect("plain alias is read")
			.as_str(),

		"crate::state::SharedApplicationState::ApplicationStateSharedApplicationState"
	);

	assert_eq!(
		Aliases.get("ServiceRegistryFn").expect("plain alias is read").as_str(),

		"crate::Binary::ServiceRegistry::Struct"
	);

	let Names = ServiceGraph::ParseRustTypeNames::Fn(&Text);

	assert!(Names.contains("Prepared"));

	assert!(Names.contains("Mode"));

	assert!(Names.contains("Shared"));
}

#[test]
fn Tauri_Managed_State_Types_Derived_From_Rust_Source() {

	let Root = TestSupport::Scratch::Dir::Fn("land-service-graph", "tree");

	std::fs::create_dir_all(Root.join("state")).expect("creates fixture");

	std::fs::write(
		Root.join("state").join("SharedApplicationState.rs"),

		"pub type Type = Arc<ApplicationState>;\n",
	)
	.expect("writes shared state");

	std::fs::write(
		Root.join("state").join("Prepared.rs"),

		[
			"use crate::state::SharedApplicationState::ApplicationStateSharedApplicationState as SharedApplicationState;",

			"pub struct Struct { pub AppStateArc:SharedApplicationState }",
		]
		.join("\n"),
	)
	.expect("writes prepared state");

	std::fs::write(
		Root.join("main.rs"),

		[
			"use crate::state::Prepared::StatePrepared as Prepared;",

			"pub struct ApplicationRunTime {}",

			"pub struct DNSPort(pub u16);",

			"fn boot(prepared: Prepared) {",

			"  let Runtime = Arc::new(ApplicationRunTime::Create(1));",

			"  app.manage(Runtime.clone());",

			"  app.manage(prepared.AppStateArc.clone());",

			"  app.manage(DNSPort::SchemeDNSPort(0));",

			"}",
		]
		.join("\n"),
	)
	.expect("writes main fixture");

	std::fs::write(
		Root.join("cmd.rs"),

		[
			"pub struct ApplicationState {}",

			"fn ok(runtime: State<'_, Arc<ApplicationRunTime>>, state: State<'_, Arc<ApplicationState>>, dns: State<'_, DNSPort>) {}",

			"fn bad(ghost: State<'_, GhostState>) {}",
		]
		.join("\n"),
	)
	.expect("writes command fixture");

	let Options = ServiceGraph::Options::ServiceGraphOptionsRow {
		MountainSource: Some(String::from(".")),
		..ServiceGraph::Options::ServiceGraphOptionsRow::default()
	};

	let Graph = ServiceGraph::BuildTauriStateGraph::Fn(&Root, &Options)
		.expect("derives the Tauri state graph");

	let mut ProviderTypes: Vec<String> = Graph
		.Providers
		.iter()
		.filter_map(|Provider| Provider.Type.clone())
		.collect();

	ProviderTypes.sort();

	assert_eq!(
		ProviderTypes,

		vec!["Arc<ApplicationRunTime>", "Arc<ApplicationState>", "DNSPort"]
	);

	assert_eq!(
		Graph
			.MissingProviders
			.iter()
			.map(|Each| Each.Type.clone())
			.collect::<Vec<_>>(),

		vec!["GhostState"]
	);

	assert!(Graph.UnresolvedProviders.is_empty());

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Profile_Reachability_Filters_Unused_Services_By_Side() {

	let Result = Result_With(
		ServiceGraph::Analysis::ServiceGraphAnalysis {
			Unused: vec![
				ServiceGraph::Model::UnusedService {
					id: String::from("browserOnly"),

					symbol: String::from("IBrowserOnly"),

					module: String::from("m1"),

					side: String::from("browser"),

					registrations: vec![
						ServiceGraph::Model::UnusedRegistration {
							registrant: String::from("r1"),

							mode: String::from("Delayed"),

							kind: String::from("registerSingleton"),
						},
					],
				},
				ServiceGraph::Model::UnusedService {
					id: String::from("nodeOnly"),

					symbol: String::from("INodeOnly"),

					module: String::from("m2"),

					side: String::from("node"),

					registrations: Vec::new(),
				},
				ServiceGraph::Model::UnusedService {
					id: String::from("bothSides"),

					symbol: String::from("IBothSides"),

					module: String::from("m3"),

					side: String::from("both"),

					registrations: Vec::new(),
				},
				ServiceGraph::Model::UnusedService {
					id: String::from("unknownSide"),

					symbol: String::from("IUnknownSide"),

					module: String::from("m4"),

					side: String::from("unknown"),

					registrations: Vec::new(),
				},
			],

			DynamicOnly: Vec::new(),

			DuplicateIDs: Vec::new(),

			DuplicateSymbols: Vec::new(),

			MultiRegistrant: Vec::new(),
		},

		Empty_Graph(),
	);

	let Browser = ServiceGraph::ProfileReachability::Fn(
		&Result,

		&ServiceGraph::Profile::ServiceGraphProfile {
			ReachableSides: vec![String::from("browser")],
			..ServiceGraph::Profile::ServiceGraphProfile::default()
		},
	);

	assert_eq!(Browser.reachableSides, vec!["browser"]);

	assert_eq!(
		Browser
			.pruneCandidates
			.iter()
			.map(|Candidate| Candidate.id.clone())
			.collect::<Vec<_>>(),

		vec!["browserOnly", "bothSides"]
	);

	assert!(Browser.disabledImpact.is_empty());

	assert_eq!(
		ServiceGraph::ProfileReachability::Fn(
			&Result,

			&ServiceGraph::Profile::ServiceGraphProfile {
				ReachableSides: vec![String::from("node")],
				DisabledModules: Vec::new(),
				IncludeUnknown: true,
			},
		)
		.pruneCandidates
		.iter()
		.map(|Candidate| Candidate.id.clone())
		.collect::<Vec<_>>(),

		vec!["nodeOnly", "bothSides", "unknownSide"]
	);
}

#[test]
fn Validate_Land_Root_Reports_Summary() {

	let Root = Runtime::Root::Fn::Fn()
		.expect("Land root is above the test working directory");

	let Options = ServiceGraph::Options::ServiceGraphOptionsRow::default();

	let Result = ServiceGraph::Validate::Fn(&Root, &Options)
		.expect("static service-graph analysis runs");

	assert!(Result.Summary.facts.services > 0);

	assert!(Result.Summary.facts.consumers > 0);

	assert!(Result.Summary.workbench.files > 0);

	assert!(Result.Summary.workbench.registrations > 0);

	assert!(Result.Summary.bag.declared > 0);

	assert!(Result.Summary.bag.populated > 0);

	assert!(Result.Summary.tauri.manageCalls > 0);

	for Finding in &Result.Findings {
		assert!(
			Finding.severity == "error" || Finding.severity == "warning",

			"unexpected severity {} for {}",

			Finding.severity,

			Finding.id
		);

		assert!(!Finding.id.is_empty());

		assert!(!Finding.message.is_empty());
	}

	let Report = ServiceGraph::Report::JSON::Fn(
		&Result,

		&[String::from(
			"workbench/contrib/issue/browser/issue.contribution.js",
		)],

		&[String::from("browser")],
	);

	for Key in [
		"ok",

		"summary",

		"findings",

		"unused",

		"dynamicOnly",

		"duplicateIDs",

		"duplicateSymbols",

		"multiRegistrant",

		"bag",

		"tauri",

		"disabledImpact",

		"profile",
	] {
		assert!(Report.get(Key).is_some(), "report key {Key} is missing");
	}

	assert!(Report["profile"].is_object());

	assert!(Report["disabledImpact"].is_array());
}
