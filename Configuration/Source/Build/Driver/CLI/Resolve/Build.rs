//! # Build::Driver::CLI::Resolve::Build: Build one profile.

/// Build one profile.
pub(crate) fn Fn(
	Argument:&Struct,

	Name:&str,

	Config:&Configuration::Struct,

	DryRun:bool,
) -> Type<()> {
	// Resolve the profile name, following an alias when the file has one. A
	// `-reactor` suffix selects the Reactor variation of the same base profile:
	// identical route and compiler profile, with ReactorBackend prepended to
	// the Cargo feature list and the Reactor icon selected.
	let Reactor_Variant = Name.ends_with(
		crate::Build::Resolution::Route::Output::Features::Reactor_Suffix,
	);

	let Resolved =
		crate::Configuration::Profile::CLI::Merge::Alias::Fn(match Reactor_Variant {
		true => Name.trim_end_matches(
			crate::Build::Resolution::Route::Output::Features::Reactor_Suffix,
		),

		false => Name,
	}, Config);

	// Map the profile onto the single Route record
	// (`Element/Mountain/.../Route.rs`): every configured profile and every
	// route profile resolves to a Route/Variant row
	// (LandRoute/Variant/Pack/Boot/Product). A route profile not declared in
	// `land-config.json` is synthesised from its row.
	let LandRoot = crate::Runtime::Root::Fn::Fn()?;

	let Route = crate::Build::Resolution::Route::Profile::For_Profile::Fn(
		&LandRoot, &Resolved,
	)?;

	let Entry:Profile = match (Config.Profiles.get(&Resolved).cloned(), &Route)
	{
		(Some(Found), _) => Found,

		(None, Some(Row)) => {
			let mut Environment:HashMap<String, String> = HashMap::new();

			for (Key, Value) in
				crate::Build::Resolution::Route::Output::Env_Pairs::Fn(Row)
			{
				Environment.insert(Key.to_string(), Value);
			}

			Profile {
				Description:Some(format!(
					"Route profile for preset {} (single Route record)",
					Row.Preset
				)),

				Workbench:Some(Row.Variant.clone()),

				Environment:Some(Environment),

				Features:None,
			}
		},

		(None, None) => {
			return Err(Enum::Refused(format!(
				"Profile '{}' not found. Available profiles: {}; route profiles: {}",
				Resolved,
				Config.Profiles.keys().cloned().collect::<Vec<_>>().join(", "),
				match crate::Build::Resolution::Route::Profile::All_Profiles::Fn(
					&LandRoot
				) {
					Ok(Rows) =>
						Rows.iter()
							.map(|Each| Each.Profile.clone())
							.collect::<Vec<_>>()
							.join(", "),

					Err(_) => String::new(),
				}
			)));
		},
	};

	// Print the build header and the Route row. The Reactor variation prints
	// the requested suffixed name; the base profile keeps its resolved name.
	let Display_Name = match Reactor_Variant {
		true => Name,

		false => Resolved.as_str(),
	};

	crate::Configuration::Profile::CLI::Present::Header::Fn(
		"Build",
		Display_Name,
		&Entry,
	);

	if let Some(Row) = &Route {
		println!(
			"Route: {}",
			crate::Build::Resolution::Route::Output::Summary::Fn(Row)
		);
	}

	// Resolve the environment with the dual-path merge.
	let mut EnvironmentVariables =
		crate::Configuration::Profile::CLI::Merge::Dual::Fn(
			&Entry,
			Config,
			Argument.MergeEnvironment,
			&Argument.EnvironmentOverride,
			Relevant,
		);

	// The compiler every profile uses unless a later layer says otherwise.
	// Rest compiles a project once per root (~6 s for the whole editor), so it
	// is the default rather than an opt-in: a profile, a template or
	// `--Env Compiler=...` still wins.
	EnvironmentVariables
		.entry("Compiler".to_string())
		.or_insert_with(|| "Rest".to_string());

	// Apply the explicit flag overrides.
	let mut EnvironmentVariables =
		crate::Configuration::Profile::CLI::Merge::Overrides::Fn(
			EnvironmentVariables,
			&Argument.Workbench,
			&Argument.NodeVersion,
			&Argument.Environment,
			&Argument.Dependency,
		);

	// The Route record is authoritative for the route keys; profile env keeps
	// its own keys (Bundle/Clean/Compile/tiers).
	if let Some(Row) = &Route {
		for (Key, Value) in
			crate::Build::Resolution::Route::Output::Env_Pairs::Fn(Row)
		{
			EnvironmentVariables.insert(Key.to_string(), Value);
		}
	}

	// Route-only profiles (and configured profiles without a feature set) have
	// no profile environment of their own. Give them the shared build defaults
	// without overriding anything a profile, template or CLI override already
	// supplied.
	Featureless_Defaults(
		&Resolved,
		Entry.Features.is_some(),
		&mut EnvironmentVariables,
	);

	// A profile whose route has a non-Tauri shell (Browser, Node) builds the
	// server tree instead of the Tauri app and stages no Node sidecar.
	let Server_Shell = match Route.as_ref() {
		Some(Row) => {
			crate::Build::Resolution::Route::Preset::Is_Server_Shell::Fn(
				&LandRoot,
				&Row.Preset,
			)?
		},

		None => false,
	};

	let Web_Shell = Web(&Resolved, &Entry);

	// Select the Node runtime a Tauri build stages: an explicit
	// NODE_VERSION/--NodeVersion wins, an unspecified one takes the highest
	// installed SideCar major numerically. A non-Tauri build that names no
	// installed runtime is left to the server path, which stages no sidecar.
	let Requested_Node_Version = EnvironmentVariables
		.get("NODE_VERSION")
		.map(|Each| Each.trim().to_string())
		.filter(|Each| !Each.is_empty());

	let Node_Triple =
		crate::Build::Contract::Target::Detect::Fn().map_err(|Cause| {
			Enum::Refused(format!("cannot detect target triple: {Cause}"))
		})?;

	match crate::Build::Contract::Target::Node::Resolve::Fn(
		&LandRoot,
		&Node_Triple,
		Requested_Node_Version.as_deref(),
	) {
		Ok(Version) => {
			EnvironmentVariables.insert("NODE_VERSION".to_string(), Version);
		},

		Err(Cause) => {
			if !(Web_Shell || Server_Shell) || Requested_Node_Version.is_some()
			{
				return Err(Enum::Refused(Cause));
			}
		},
	}

	// Resolve the one Rest–Sky plan row after the Route environment is merged,
	// then publish its LandBundle* pairs for the bundle step and Sky.
	let Decision = crate::Build::Contract::Decision::Resolve::Fn(
		&Resolved,
		Route.as_ref(),
		&EnvironmentVariables,
	)?;

	for (Key, Value) in
		crate::Build::Contract::Decision::Env_Pairs::Fn(&Decision)
	{
		EnvironmentVariables.insert(Key.to_string(), Value);
	}

	// Upstream-test staging is an explicit build axis: normalize and publish
	// its gate/selection into the resolved environment (so `Rest_Producer` and
	// every downstream stage see it) and refuse it for release/production
	// profiles. Ambient `LandTestMode` cannot leak into a product build:
	// `LandTestMode=0` is published explicitly.
	//
	// First-class `--Test` / `--TestRoots` flags publish the same axis:
	// `--Test` turns the gate on (and requires the `TestStage` feature in both
	// Maintain and Rest), `--TestRoots` selects the roots and is only valid
	// with `--Test`. An explicit `--Env LandTestMode=0` is overridden by
	// `--Test`, because the flag is the more specific request.
	if Argument.Test {
		EnvironmentVariables
			.insert(String::from("LandTestMode"), String::from("1"));

		if let Some(Roots) = &Argument.TestRoots {
			if !Roots.trim().is_empty() {
				EnvironmentVariables
					.insert(String::from("LandTestRoots"), Roots.clone());
			}
		}
	} else if Argument.TestRoots.is_some() {
		return Err(Enum::Refused(String::from(
			"--TestRoots requires --Test: upstream test staging is opt-in and \
			 never enabled by the roots flag alone",
		)));
	}

	crate::Build::Driver::CLI::Environment::Test_Build::Publish(
		&Resolved,
		Decision.Release,
		&mut EnvironmentVariables,
	)
	.map_err(Enum::Refused)?;

	// Publish the Cargo feature set for this route/profile before the build
	// child runs. Generated route profiles read their one generated
	// descriptor; only a custom profile falls back to the source-table
	// composer. Every profile composes the unified `FeatureCore`; caller-
	// supplied CargoFeatures follow it without duplicates, then the
	// `ReactorBackend` plan umbrella, `RestReactorBuild` for a Rest-kind
	// Reactor profile, and `DebugREPL` + `DevLog` for debug profiles.
	let Profile_Descriptor =
		crate::Build::Resolution::Profile_Descriptor::Find(Name).or_else(
			|| crate::Build::Resolution::Profile_Descriptor::Find(&Resolved),
		);

	match Profile_Descriptor {
		Some(Descriptor) => {
			crate::Build::Resolution::Profile_Descriptor::Apply(
				Descriptor,
				&mut EnvironmentVariables,
			);
		},

		None => {
			let Cargo_Features =
				crate::Build::Resolution::Route::Output::Cargo_Features::Fn(
					&LandRoot,
					&Resolved,
					Route.as_ref().map(|Row| Row.Preset.as_str()),
					Reactor_Variant,
					EnvironmentVariables
						.get("CargoFeatures")
						.map(String::as_str),
				)
				.map_err(|Cause| {
					Enum::Refused(format!("route features: {Cause}"))
				})?;

			if !Cargo_Features.is_empty() {
				EnvironmentVariables.insert(
					String::from("CargoFeatures"),
					Cargo_Features.join(","),
				);
			}
		},
	}

	// A capability tier or build flag can select code that is compiled only
	// behind a Cargo feature (`TierWebSocket=Mist` -> `MistWebSocket`,
	// truthy `MistDNS` -> `MistDNS`). Derive those features from the same
	// resolved environment the child build receives and merge them into the
	// published `CargoFeatures` list, so the flavor overlay that declares the
	// tier cannot compile its implementation out.
	let Tier_Features =
		crate::Codegen::Output::Tier::CargoFeatures::Of(|Key| {
			EnvironmentVariables.get(Key).map(String::as_str)
		});

	if !Tier_Features.is_empty() {
		let mut Published:Vec<String> = EnvironmentVariables
			.get("CargoFeatures")
			.map(|Each| {
				Each.split(',')
					.map(str::trim)
					.filter(|Each| !Each.is_empty())
					.map(str::to_string)
					.collect()
			})
			.unwrap_or_default();

		for Feature in Tier_Features {
			if !Published.iter().any(|Known| Known.as_str() == Feature) {
				Published.push(Feature.to_string());
			}
		}

		EnvironmentVariables
			.insert(String::from("CargoFeatures"), Published.join(","));
	}

	// Air is a separate sidecar binary, so its selected Cargo features travel
	// in `AirFeatures` instead of Mountain's `CargoFeatures`. Desktop
	// `-reactor` profiles select `ReactorIndexing`; Rest-kind profiles build
	// no Air sidecar and base profiles leave Air on its legacy path. An
	// explicit `AirFeatures` environment override is trimmed and deduplicated
	// through the same pure composer the profile generator reads.
	let Reactor_Plan = Reactor_Variant
		|| EnvironmentVariables
			.get("CargoFeatures")
			.map(|Each| {
				Each.split(',').any(|Feature| {
					Feature.trim()

						== crate::Build::Resolution::Route::Output::Features::Reactor_Umbrella
				})
			})
			.unwrap_or(false);

	let Air_Features =
		crate::Build::Resolution::Route::Output::Cargo_Features::Air_Features(
			Reactor_Plan,
			Server_Shell || Web_Shell,
			EnvironmentVariables.get("AirFeatures").map(String::as_str),
		);

	if Air_Features.is_empty() {
		EnvironmentVariables.remove("AirFeatures");
	} else {
		EnvironmentVariables
			.insert(String::from("AirFeatures"), Air_Features.join(","));

		EnvironmentVariables
			.insert(String::from("LAND_REACTOR_INDEXING"), String::from("1"));
	}

	println!(
		"Decision: {}",
		crate::Build::Contract::Decision::Summary::Fn(&Decision)
	);

	// Derive every generated mirror from its source registry before the build
	// consumes it (channel registry, channel routes, defines, IPC handlers,
	// stubs, Sky events, product identity, tier and swallow rules): the build
	// system is the only producer, so no mirror is hand-edited or hand-synced.
	if !DryRun {
		// Facts first: verify the Rest fact snapshot and regenerate stale facts
		// through the existing Rest generator before any derivation consumes
		// them. `LAND_FACTS_MODE=check` refuses instead of writing.
		// `Auto_Gated` is `Auto` unless the opt-in `Reactor` feature +
		// `LAND_REACTOR_FACTS` route the ensure through `Facts::Proactor`.
		crate::Facts::Ensure::Auto_Gated(&LandRoot)
			.map_err(crate::Runtime::Error::Enum::Refused)?;

		crate::Build::Driver::Derive::Fn(&LandRoot)?;

		// The verification manifest is the stored expectation the Water harness
		// compares against; derive it from the Route row, product identity,
		// host resolution and discard vocabulary before the build consumes
		// them.
		if let Some(Row) = &Route {
			crate::Build::Driver::Verify::Fn(
				&LandRoot,
				&Resolved,
				Row,
				&EnvironmentVariables,
			)?;
		}
	}

	// Resolve the constraints the profile asks for when it declares features.
	// The workbench names the host and the flags decide the constraints; a
	// profile without features has no host, so no desired row is resolved.
	let Workbench = M!(Entry.Workbench.clone() |> Default);

	let mut Pairs:Vec<(String, bool)> = M!(Entry
		.Features
		.as_ref()
		.map(|Each| {
			Each.iter().map(|(Key, Value)| (Key.clone(), *Value)).collect()
		})
		|> Default);

	Pairs.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	let Wanted = match &Entry.Features {
		Some(_) => {
			match Store::Contract::Constraint::From::Fn(&Workbench, &Pairs) {
				Ok(Row) => Some(Row),

				// Known Store gap (Electron has no destination yet): keep the
				// profile and its Route row, report the gap, and let the build
				// take the legacy path instead of refusing the whole profile.
				Err(Cause) if Cause.contains("has no destination yet") => {
					println!(
						"constraint gap: {Cause} (Route row still resolved)"
					);

					None
				},

				Err(Cause) => {
					return Err(Enum::Refused(format!(
						"profile {Resolved}: {Cause}"
					)));
				},
			}
		},

		None => None,
	};

	// A dry run prints the constraints and the selection they derive, and
	// never writes the store.
	match (DryRun, &Wanted) {
		(true, Some(Row)) => {
			let Required:Vec<&str> =
				Row.Required.iter().map(|Each| Each.as_str()).collect();

			let Forbidden:Vec<&str> =
				Row.Forbidden.iter().map(|Each| Each.as_str()).collect();

			println!(
				"constraint Host={} Required=[{}] Forbidden=[{}]",
				Row.Host,
				Required.join(", "),
				Forbidden.join(", ")
			);

			match Store::Contract::Selection::Derive::Fn(
				&Row,
				&Store::Contract::Composition::Defaults(),
				&Store::Contract::Capability::Defaults(),
			) {
				Ok(Selection) => {
					println!("selection {}", Selection.Composition);

					match Store::Workflow::Port::Defaults()
						.into_iter()
						.find(|Each| Each.ID == "Procedure/Export")
					{
						Some(ExportPort) => {
							let Input =
								Projective::File::Digest_Of::Fn(&format!(
									"{}|{}|{}",
									Row.Host,
									Row.Required.join(","),
									Selection.Composition
								));

							match Store::Workflow::Procedure::Plan::Fn(
								&ExportPort,
								&Resolved,
								&Input,
							) {
								Ok(Steps) => {
									println!(
										"export plan {}",

										Store::Workflow::Procedure::Plan_Digest::Fn(&Steps)
									);

									for (Index, Step) in
										Steps.iter().enumerate()
									{
										println!(
											"export step {}/{} {} digest={}",
											Index + 1,
											Steps.len(),
											Step.ID,
											&Step.Digest[..12]
										);
									}
								},

								Err(Cause) => {
									println!("export plan refused: {Cause}");
								},
							}
						},

						None => {
							println!(
								"export plan refused: port `Procedure/Export` \
								 is not declared"
							);
						},
					}
				},

				Err(Cause) => {
					println!("selection refused: {Cause}");
				},
			}
		},

		_ => {},
	}

	// A real run writes the constraint row and derives the selection when the
	// store exists; an absent store is left for the later steps to handle.
	match (DryRun, &Wanted) {
		(false, Some(Row)) => {
			let Root = std::env::current_dir().map_err(|Cause| {
				Enum::Command(format!("current directory: {Cause}"))
			})?;

			let Knowledge = Root.join("Target/Knowledge.redb");

			if !crate::Build::Driver::Export::Store::Absent::Fn(&Knowledge) {
				Store::Contract::Constraint::Write(&Knowledge, &[Row.clone()])
					.map_err(|Cause| {
						Enum::Refused(format!(
							"constraint for profile {Resolved}: {Cause}"
						))
					})?;

				Store::Flow::Reducer::Run::Fn(&Knowledge, "Selection::Derive")
					.map_err(|Cause| {
						Enum::Refused(format!(
							"selection for profile {Resolved}: {Cause}"
						))
					})?;
			}
		},

		_ => {},
	}

	// Print the resolved configuration.
	if Argument.Verbose || DryRun {
		crate::Configuration::Profile::CLI::Present::Print::Fn(
			&EnvironmentVariables,
			"  ",
		);
	}

	// A dry run stops here.
	match DryRun {
		true => {
			println!("\nDry run complete. No changes made.");

			return Ok(());
		},

		false => {},
	}

	// A profile with features runs the export procedure through the runner:
	// the plan's hooks execute in order, each step records its outcome, and
	// a fully ran plan settles with one receipt.
	match &Wanted {
		Some(Row) => {
			let Root = std::env::current_dir().map_err(|Cause| {
				Enum::Command(format!("current directory: {Cause}"))
			})?;

			let Knowledge = Root.join("Target/Knowledge.redb");

			let Selection = Store::Contract::Selection::Derive::Fn(
				Row,
				&Store::Contract::Composition::Defaults(),
				&Store::Contract::Capability::Defaults(),
			)
			.map_err(|Cause| {
				Enum::Refused(format!(
					"selection for profile {Resolved}: {Cause}"
				))
			})?;

			let ExportPort = Store::Workflow::Port::Defaults()
				.into_iter()
				.find(|Each| Each.ID == "Procedure/Export")
				.ok_or_else(|| {
					Enum::Refused(format!(
						"export plan refused: port `Procedure/Export` is not \
						 declared"
					))
				})?;

			let Input = Projective::File::Digest_Of::Fn(&format!(
				"{}|{}|{}",
				Row.Host,
				Row.Required.join(","),
				Selection.Composition
			));

			let Plan = Store::Workflow::Procedure::Plan::Fn(
				&ExportPort,
				&Resolved,
				&Input,
			)
			.map_err(|Cause| {
				Enum::Refused(format!("export {Resolved}: {Cause}"))
			})?;

			let Release =
				crate::Build::Resolution::Profile_Descriptor::Is_Release(
					&Resolved,
					&EnvironmentVariables,
				);

			let Context =
				crate::Build::Driver::Export::Contract::Context::Struct {
					BuildArgs:Argument.BuildArgs.clone(),

					Config:Config.clone(),

					Constraint:Row.clone(),

					Environment:EnvironmentVariables.clone(),

					Knowledge:Knowledge.clone(),

					Profile:Resolved.clone(),

					Rest:Constructive::Requirement::Binary::Fn(
						"Rest", &Root, Release,
					),

					Root:Root.clone(),

					Selection:Selection.clone(),
				};

			let (Steps, Outcome) =
				crate::Build::Driver::Export::Pipeline::Run::Fn(
					&Plan, &Context,
				);

			crate::Build::Driver::Procedure::Finish::Fn(
				&Knowledge,
				&Steps,
				Outcome,
				!crate::Build::Driver::Export::Store::Absent::Fn(&Knowledge),
				&crate::Build::Driver::Procedure::Settle::Struct {
					Name:"export",

					Procedure:"Procedure/Export",

					Receipt_Prefix:&Resolved,

					Subject:&Resolved,

					Scope:&format!("profile {Resolved}"),
				},
			)?;

			return Ok(());
		},

		// A profile without features has no constraint, so no export plan:
		// the legacy path prepares the tree and runs the build.
		None => {},
	}

	// A non-Tauri profile builds the server tree instead of the Tauri app: the
	// product already exists as `Rest server`, so this branch selects it.
	if Web_Shell || Server_Shell {
		return Server(&Resolved, &EnvironmentVariables);
	}

	// Opt-in: run the legacy `Prepare -> Execute -> Size` sequence through the
	// single-owner `Build::Coordinator` when this build has the `Reactor`
	// Cargo feature and `LAND_REACTOR_BUILD_STAGES` is truthy. The synchronous
	// sequence below stays the default and is the fallback inside a Tokio
	// runtime or when the coordinator runtime cannot be built; a failing
	// `Prepare`/`Execute` keeps its original typed error.
	#[cfg(feature = "Reactor")]
	{
		if crate::Build::Coordinator::Requested() {
			if let Some(Outcome) = crate::Build::Coordinator::Run_Legacy(
				&Resolved,
				Config,
				&EnvironmentVariables,
				&Argument.BuildArgs,
			) {
				return Outcome;
			}
		}
	}

	// Prepare what the build consumes before it consumes it.
	Prepare(&EnvironmentVariables)?;

	// Execute the build.
	Execute(&Resolved, Config, &EnvironmentVariables, &Argument.BuildArgs)?;

	Size(&Resolved, &EnvironmentVariables);

	Ok(())
}

use std::{collections::HashMap, path::PathBuf};

use colored::Colorize;

use crate::{
	Build::Driver::CLI::{
		Compile::{
			Collect_Rewrite_Sources::Fn as Collect_Rewrite_Sources,
			Compile_Cocoon::Fn as Compile_Cocoon,
			Compile_Wind::Fn as Compile_Wind,
			Rest_Rewrite_Digest::Fn as Rest_Rewrite_Digest,
			Wind_IPC_Digest::Fn as Wind_IPC_Digest,
		},
		Environment::{
			Featureless_Defaults::Fn as Featureless_Defaults,
			Prepare_Embedded_Frontend::Fn as Prepare_Embedded_Frontend,
			Publish_Environment::Fn as Publish_Environment,
			Relevant::Fn as Relevant,
			Web::Fn as Web,
		},
		Producer::Rest_Producer::Struct as Rest_Producer,
		Resolve::{
			Dispatch::Fn as Dispatch,
			Route_Profiles::Fn as Route_Profiles,
			Route_Show::Fn as Route_Show,
			VariantBuild::Fn as VariantBuild,
		},
		Size::{Dir_Bytes::Fn as Dir_Bytes, Size::Fn as Size},
		Stage::{
			Execute::Fn as Execute,
			Prepare::Fn as Prepare,
			Server::Fn as Server,
			Stage_Sidecar::Fn as Stage_Sidecar,
			TauriConfigOverride::Fn as TauriConfigOverride,
		},
	},
	CLI::Build::{Argument::Struct, Verb::Enum as Verb},
	Configuration,
	Configuration::Profile::Struct as Profile,
	Runtime::{
		Command::Stream,
		Error::{Enum, Result::Type},
	},
};
use self::Fn as Build;
