//! # Build::Driver::CLI::Resolve::Route_Show: Show and resolve one profile through the canonical plan

/// Show one profile through the canonical plan resolver: the declared profile
/// details and the resolved plan fields, including generated `-reactor`
/// variations.
pub(crate) fn Fn(
	Name:&str,

	Config:&Configuration::Struct,

	Overrides:&[(String, String)],
) -> Type<()> {

	let LandRoot = crate::Runtime::Root::Fn::Fn()?;

	let Context = crate::Build::Resolution::Plan::Resolve(
		&LandRoot,

		Name,

		Overrides,

		&[],

		Config,
	)?;

	let Plan = &Context.Plan;

	println!("\nProfile:: {}", Plan.Profile.green());

	println!("{}\n", "=".repeat(50));

	Print_Declared(&Context.Entry, Config, "  ", true);

	// The configured build-command heuristic stays for the profiles the file
	// declares; every profile prints the canonical plan commands below.
	if Config.Profiles.contains_key(&Plan.Base) {
		println!(
			"\nBuild Command: {}",

			crate::Configuration::Profile::CLI::Inspect::Command::Fn(
				&Plan.Base, Config
			)
		);
	}

	Print_Plan(&Context, "  ");

	println!();

	Ok(())
}

/// Resolve one profile through the canonical plan resolver and render the
/// requested output format.
pub(crate) fn Resolve(
	Name:&str,

	Config:&Configuration::Struct,

	Overrides:&[(String, String)],

	Format:&crate::Configuration::Output::Format::Enum,
) -> Type<()> {

	let LandRoot = crate::Runtime::Root::Fn::Fn()?;

	let Context = crate::Build::Resolution::Plan::Resolve(
		&LandRoot,

		Name,

		Overrides,

		&[],

		Config,
	)?;

	match Format {
		crate::Configuration::Output::Format::Enum::Table => {
			Print_Table(&Context, "  ");

			Ok(())
		},

		crate::Configuration::Output::Format::Enum::JSON => {
			let Text = Render_JSON(&Context).map_err(Enum::Manifest)?;

			println!("{Text}");

			Ok(())
		},

		crate::Configuration::Output::Format::Enum::Environment => {
			print!("{}", Render_Environment(&Context));

			Ok(())
		},
	}
}

/// Print the configured profile details (description, workbench, declared
/// environment and declared features) from the resolved profile entry.
fn Print_Declared(
	Entry:&Profile,

	Config:&Configuration::Struct,

	Indent:&str,

	Workbench_Details:bool,
) {

	if let Some(Description) = &Entry.Description {
		println!("Description: {}", Description);
	}

	if let Some(Workbench) = &Entry.Workbench {
		println!("\nWorkbench:");

		println!("{Indent}Type: {}", Workbench);

		if Workbench_Details {
			if let Some(WorkbenchConfig) = &Config.Workbench {
				if let Some(Features) = &WorkbenchConfig.Features {
					if let Some(Found) = Features.get(Workbench) {
						crate::Configuration::Profile::CLI::Present::Print_Workbench::Fn(
							Found,
						);
					}
				}
			}
		}
	}

	println!("\nEnvironment Variables:");

	if let Some(Environment) = &Entry.Environment {
		let mut SortedEnvironment:Vec<_> = Environment.iter().collect();

		SortedEnvironment.sort_by_key(|(Key, _)| Key.as_str());

		for (Key, Value) in SortedEnvironment {
			println!("{Indent}{:<25} = {}", Key, Value);
		}
	}

	if let Some(Features) = &Entry.Features {
		println!("\nFeatures:");

		println!("\n{Indent}Enabled:");

		let mut SortedFeatures:Vec<_> =
			Features.iter().filter(|(_, Enabled)| **Enabled).collect();

		SortedFeatures.sort_by_key(|(Key, _)| Key.as_str());

		for (Feature, _) in &SortedFeatures {
			println!("{Indent}{:<30}", Feature.green());
		}
	}
}

/// Print every canonical plan field and the resolved Route summary.
pub(crate) fn Print_Plan(Context:&Plan_Context, Indent:&str) {

	let Plan = &Context.Plan;

	if let Some(Row) = &Context.Route {
		println!("\nRoute:");

		println!(
			"{Indent}{}",

			crate::Build::Resolution::Route::Output::Summary::Fn(Row)
		);
	}

	println!("\nPlan:");

	println!("{Indent}Schema: {}", Plan.Schema);

	println!("{Indent}Profile: {}", Plan.Profile);

	println!("{Indent}Base: {}", Plan.Base);

	println!("{Indent}Reactor: {}", Plan.Reactor);

	println!("{Indent}Features: {}", Plan.Features.join(","));

	println!("{Indent}AirFeatures: {}", Plan.Air_Features.join(","));

	println!("{Indent}Route: {}", Plan.Route);

	println!("{Indent}LandRoute: {}", Plan.Land_Route);

	println!("{Indent}Variant: {}", Plan.Variant);

	println!("{Indent}BundleVariant: {}", Plan.Bundle_Variant);

	println!("{Indent}Flavor: {}", Plan.Flavor);

	println!("{Indent}Icon: {}", Plan.Icon);

	println!("{Indent}OutDir: {}", Plan.Out_Dir);

	println!("{Indent}Staging: {}", Plan.Staging);

	println!("{Indent}PackagePath: {}", Plan.Package_Path);

	println!("{Indent}Shell: {}", Plan.Shell);

	println!("{Indent}Preset: {}", Plan.Preset);

	println!("{Indent}CargoProfile: {}", Plan.Cargo_Profile);

	println!("{Indent}Release: {}", Plan.Release);

	println!("{Indent}BundleMode: {}", Plan.Bundle_Mode);

	println!("{Indent}RequiresDebugRepl: {}", Plan.Requires_Debug_REPL);

	println!("{Indent}BuildId: {}", Plan.Build_ID);

	println!("{Indent}Commands:");

	for Command in &Plan.Commands {
		println!("{Indent}  {Command}");
	}
}

/// Print the table format: the profile header, declared environment/features
/// and the canonical plan fields.
fn Print_Table(Context:&Plan_Context, Indent:&str) {

	let Plan = &Context.Plan;

	let Entry = &Context.Entry;

	println!("\nResolved Profile:: {}", Plan.Profile.green());

	println!("{}\n", "=".repeat(50));

	if let Some(Row) = &Context.Route {
		println!(
			"Route: {}\n",

			crate::Build::Resolution::Route::Output::Summary::Fn(Row)
		);
	}

	if let Some(Description) = &Entry.Description {
		println!("Description: {Description}");
	}

	if let Some(Workbench) = &Entry.Workbench {
		println!("Workbench: {Workbench}");
	}

	if let Some(Environment) = &Entry.Environment {
		println!("\nEnvironment Variables ({}):", Environment.len());

		let mut SortedEnvironment:Vec<_> = Environment.iter().collect();

		SortedEnvironment.sort_by_key(|(Key, _)| Key.as_str());

		for (Key, Value) in SortedEnvironment {
			println!("{Indent}{} = {}", Key.green(), Value);
		}
	}

	if let Some(Features) = &Entry.Features {
		println!("\nFeatures ({}):", Features.len());

		let mut SortedFeatures:Vec<_> = Features.iter().collect();

		SortedFeatures.sort_by_key(|(Key, _)| Key.as_str());

		for (Feature, Enabled) in SortedFeatures {
			println!(
				"{Indent}{} {Feature}",

				(match *Enabled {
					true => "[X]",

					false => "[ ]",
				})
			);
		}
	}

	Print_Plan(Context, Indent);

	println!();
}

/// Render the JSON format: the legacy `Profile`/`Route`/`Description`/
/// `Workbench`/`Environment`/`Features` keys plus every canonical plan field
/// at the top level.
fn Render_JSON(Context:&Plan_Context) -> Result<String, String> {

	let Plan = &Context.Plan;

	let Entry = &Context.Entry;

	let Route_Summary = Context
		.Route
		.as_ref()
		.map(crate::Build::Resolution::Route::Output::Summary::Fn);

	let mut Declared_Environment:BBTreeMap<String, String> = BBTreeMap::new();

	if let Some(Environment) = &Entry.Environment {
		for (Key, Value) in Environment {
			Declared_Environment.insert(Key.clone(), Value.clone());
		}
	}

	let mut Declared_Features:BBTreeMap<String, bool> = BBTreeMap::new();

	if let Some(Features) = &Entry.Features {
		for (Key, Value) in Features {
			Declared_Features.insert(Key.clone(), *Value);
		}
	}

	let mut Document = serde_json::Map::new();

	Document.insert(
		String::from("Profile"),

		serde_json::Value::String(Plan.Profile.clone()),
	);

	Document.insert(
		String::from("Route"),

		match &Route_Summary {
			Some(Text) => serde_json::Value::String(Text.clone()),

			None => serde_json::Value::Null,
		},
	);

	Document.insert(
		String::from("Description"),

		match &Entry.Description {
			Some(Text) => serde_json::Value::String(Text.clone()),

			None => serde_json::Value::Null,
		},
	);

	Document.insert(
		String::from("Workbench"),

		match &Entry.Workbench {
			Some(Text) => serde_json::Value::String(Text.clone()),

			None => serde_json::Value::Null,
		},
	);

	Document.insert(
		String::from("Environment"),

		serde_json::to_value(&Declared_Environment)
			.map_err(|Cause| format!("resolve JSON: {Cause}"))?,
	);

	Document.insert(
		String::from("Features"),

		serde_json::to_value(&Declared_Features)
			.map_err(|Cause| format!("resolve JSON: {Cause}"))?,
	);

	match serde_json::to_value(Plan)
		.map_err(|Cause| format!("resolve JSON: {Cause}"))?
	{
		serde_json::Value::Object(Fields) => {
			for (Key, Value) in Fields {
				Document.insert(Key, Value);
			}
		},

		_ => return Err(String::from("resolve JSON: plan is not an object")),
	}

	serde_json::to_string_pretty(&serde_json::Value::Object(Document))
		.map_err(|Cause| format!("resolve JSON: {Cause}"))
}

/// Render the canonical resolved environment as sorted shell assignments using
/// the existing `Resolve::Environment` renderer.
fn Render_Environment(Context:&Plan_Context) -> String {

	let mut Environment:BBTreeMap<String, String> = BBTreeMap::new();

	for (Key, Value) in &Context.Environment {
		Environment.insert(Key.clone(), Value.clone());
	}

	let Model =
		crate::Configuration::Profile::CLI::Inspect::Resolve::Model::Struct {
			Name:Context.Plan.Profile.clone(),

			Route:Context
				.Route
				.as_ref()
				.map(crate::Build::Resolution::Route::Output::Summary::Fn),

			Description:Context.Entry.Description.clone(),

			Workbench:Context.Entry.Workbench.clone(),

			Environment,

			Environment_Declared:true,

			Features:BBTreeMap::new(),

			Features_Declared:false,
		};

	crate::Configuration::Profile::CLI::Inspect::Resolve::Environment::Fn(
		&Model,
	)
}

#[cfg(test)]
mod Tests {
	use std::path::{Path, PathBuf};

	use super::{Render_Environment, Render_JSON};

	fn Root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }

	/// Resolve JSON keeps the legacy declared keys and adds every canonical
	/// plan field, including for a generated `-reactor` variation.
	#[test]
	fn ResolveJSONCarriesLegacyAndPlanFields() {
		let Root = Root();

		let Config =
			crate::Configuration::Load::Workspace::Fn(&Root.to_string_lossy())
				.expect("workspace configuration");

		let Context = crate::Build::Resolution::Plan::Resolve(
			&Root,

			"debug-bundled-reactor",

			&[],

			&[],

			&Config,
		)
		.expect("debug-bundled-reactor context");

		let Text = Render_JSON(&Context).expect("render JSON");

		let Value:serde_json::Value =
			serde_json::from_str(&Text).expect("valid JSON");

		assert_eq!(Value["Profile"], "debug-bundled-reactor");

		assert_eq!(Value["profile"], "debug-bundled-reactor");

		assert_eq!(Value["base"], "debug-bundled");

		assert_eq!(Value["reactor"], true);

		assert_eq!(Value["features"][0], "FeatureCore");

		assert_eq!(Value["airFeatures"][0], "ReactorIndexing");

		assert_eq!(Value["route"], "Bundled");

		assert_eq!(Value["variant"], "Bundled/Workbench");

		assert_eq!(Value["flavor"], "IWTNMMMMMM");

		assert_eq!(Value["icon"], "reactor");

		assert_eq!(Value["outDir"], "Target/debug");

		assert_eq!(Value["staging"], "Bundled/Reactor/debug-bundled-reactor");

		assert_eq!(Value["requiresDebugRepl"], true);

		assert_eq!(Value["bundleMode"], "bundled");

		assert_eq!(Value["shell"], "Tauri");

		assert_eq!(
			Value["commands"][0],

			"Maintain Build --Profile debug-bundled-reactor -- --no-bundle"
		);

		assert!(Value["Environment"].is_object());

		assert!(Value["Features"].is_object());
	}

	/// Resolve `Env` prints the canonical resolved environment, not only the
	/// declared profile env block.
	#[test]
	fn ResolveEnvironmentCarriesCanonicalValues() {
		let Root = Root();

		let Config =
			crate::Configuration::Load::Workspace::Fn(&Root.to_string_lossy())
				.expect("workspace configuration");

		let Context = crate::Build::Resolution::Plan::Resolve(
			&Root,

			"debug-bundled-reactor",

			&[],

			&[],

			&Config,
		)
		.expect("debug-bundled-reactor context");

		let Text = Render_Environment(&Context);

		assert!(
			Text.contains(
				"CargoFeatures='FeatureCore,ReactorBackend,DebugREPL,DevLog'"
			),

			"{Text}"
		);

		assert!(Text.contains("AirFeatures='ReactorIndexing'"), "{Text}");

		assert!(Text.contains("IconVariant='reactor'"), "{Text}");
	}
}

use bbtree::unsync::BBTreeMap;

use colored::Colorize;

use crate::{
	Build::Resolution::Plan::Context as Plan_Context,
	Configuration,
	Configuration::Profile::Struct as Profile,
	Runtime::Error::{Enum, Result::Type},
};
