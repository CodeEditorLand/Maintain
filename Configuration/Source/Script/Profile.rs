//! # Script::Profile: list, show or validate the build profiles
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>, <Chosen>, <Name>, <DryRun>) -> Type<()>`: runs one
//!   `Action::Enum` against `.vscode/land-config.json` or one of the two static
//!   tables.
//! - `MUST` read the profiles from `Configuration::Load::Workspace`, never a
//!   second list (mechanism: `Load`).
//! - `MUST` refuse a missing profile name for `Show` and `Validate` (mechanism:
//!   `Enum::Refused` in `Show` and `Validate`).
//! - `MUST` refuse an unknown profile name (mechanism: `Enum::Refused` in
//!   `Show` and `Validate`).
//! - `MUST NOT` write: every action prints, so `<DryRun>` is unused.
//!
//! ## Limits
//!
//! - Does not validate a profile's environment or features against the build;
//!   it only checks that the name is declared.
//! - Does not read `.vscode/land-config.json` for `Workbenches` or `Features`:
//!   those two tables are static text.
//!
//! Implementation detail: `Load`, `List`, `Show`, `Validate`, `Workbenches`,
//! `Features` and `Header` are the renderers `Fn` calls.

use std::path::Path;

use crate::{
	Configuration,
	Runtime::Error::{Enum, Result::Type},
	Script::Action,
};

/// Run one `profile` action.
///
/// # Errors
///
/// Returns `Enum::Refused` when the configuration cannot be loaded, when a
/// required profile name is missing, or when the profile is unknown.
pub fn Fn(
	LandRoot:&Path,

	Chosen:Action::Enum,

	Name:Option<&str>,

	_DryRun:bool,
) -> Type<()> {

	match Chosen {
		Action::Enum::List => List(LandRoot),

		Action::Enum::Show => Show(LandRoot, Name),

		Action::Enum::Validate => Validate(LandRoot, Name),

		Action::Enum::Workbenches => {
			Workbenches();

			Ok(())
		},

		Action::Enum::Features => {
			Features();

			Ok(())
		},
	}
}

/// Load the workspace configuration whose profiles this module reports.
fn Load(LandRoot:&Path) -> Type<Configuration::Struct> {

	let Root = M!(LandRoot |> Lossy);

	Configuration::Load::Workspace::Fn(&Root).map_err(|Cause| {
		Enum::Refused(format!("configuration not loaded: {Cause}"))
	})
}

/// List every build profile the configuration declares.
fn List(LandRoot:&Path) -> Type<()> {

	let Config = Load(LandRoot)?;

	let mut Names:Vec<&String> = Config.Profiles.keys().collect();

	Names.sort();

	Header("Available Build Profiles");

	println!();

	for Name in Names {
		let Entry = &Config.Profiles[Name];

		println!(
			"  {:<24} - {} [{}]",

			Name,

			Entry.Description.as_deref().unwrap_or("-"),

			Entry.Workbench.as_deref().unwrap_or("-")
		);
	}

	Ok(())
}

/// Show one build profile.
fn Show(LandRoot:&Path, Name:Option<&str>) -> Type<()> {

	let Name = M!(Take_Some_Or(Name, Name, {
		return Err(Enum::Refused(
			"profile name required for show".to_string(),
		));
	}));

	let Config = Load(LandRoot)?;

	let Entry = M!(Let_Some(Config.Profiles.get(Name), Entry, {
		return Err(Enum::Refused(format!("unknown profile: {Name}")));
	}));

	Header(&format!("Profile: {}", Name));

	println!("Description: {}", Entry.Description.as_deref().unwrap_or("-"));

	println!("Workbench: {}", Entry.Workbench.as_deref().unwrap_or("-"));

	println!();

	println!("Environment Variables:");

	match &Entry.Environment {
		Some(Environment) => {
			let mut Keys:Vec<&String> = Environment.keys().collect();

			Keys.sort();

			for Key in Keys {
				println!("  {}={}", Key, Environment[Key]);
			}
		},

		None => {},
	}

	println!();

	println!("Features:");

	match &Entry.Features {
		Some(Features) => {
			let mut Keys:Vec<&String> = Features.keys().collect();

			Keys.sort();

			for Key in Keys {
				println!("  {}: {}", Key, Features[Key]);
			}
		},

		None => {},
	}

	Ok(())
}

/// Validate one build profile.
fn Validate(LandRoot:&Path, Name:Option<&str>) -> Type<()> {

	let Name = M!(Take_Some_Or(Name, Name, {
		return Err(Enum::Refused(
			"profile name required for validate".to_string(),
		));
	}));

	let Config = Load(LandRoot)?;

	Header(&format!("Validating Profile: {}", Name));

	if !Config.Profiles.contains_key(Name) {
		let mut Known:Vec<&String> = Config.Profiles.keys().collect();

		Known.sort();

		println!("Profile '{}' is not recognized", Name);

		println!();

		println!(
			"Known profiles: {}",

			Known
				.iter()
				.map(|Each| Each.as_str())
				.collect::<Vec<_>>()
				.join(" ")
		);

		return Err(Enum::Refused(format!("unknown profile: {}", Name)));
	}

	println!("Profile '{}' is valid", Name);

	println!();

	Show(LandRoot, Some(Name))
}

/// List every workbench.
fn Workbenches() {

	Header("Available Workbenches");

	println!();

	println!("Mountain (RECOMMENDED)");

	println!("  Route: /Mountain");

	println!("  Coverage: 80-90%");

	println!("  Complexity: Medium");

	println!(concat!(
		"  Features: Direct Mountain IPC, Wind services, ",

		"Effect-TS bootstrap",
	));

	println!(concat!(
		"  Use for: Tauri desktop, Production use, Maximum ",

		"compatibility",
	));

	println!();

	println!("Browser");

	println!("  Route: /Browser");

	println!("  Coverage: 70-80%");

	println!("  Complexity: Low");

	println!("  Features: No polyfills, Web-optimized, Fastest startup");

	println!(concat!(
		"  Use for: Web deployment, Quick testing, Minimal ",

		"setup",
	));

	println!();

	println!("Wind");

	println!("  Route: /Wind");

	println!("  Coverage: 60-70%");

	println!("  Complexity: High");

	println!(concat!(
		"  Features: Native components, Custom workbench, ",

		"Wind services",
	));

	println!("  Use for: Custom UI, Experimental features");

	println!();

	println!("Electron");

	println!("  Route: /Electron");

	println!("  Coverage: 95%+");

	println!("  Complexity: High");

	println!(concat!(
		"  Features: Full Electron APIs, Comprehensive ",

		"polyfills",
	));

	println!(concat!(
		"  Use for: Maximum VSCode compatibility, Extension ",

		"support",
	));

	println!();

	println!("BrowserProxy");

	println!("  Route: /BrowserProxy");

	println!("  Coverage: 70-80%");

	println!("  Complexity: Medium");

	println!("  Features: Mountain proxy, Service delegation");

	println!("  Use for: Proxy-based deployment");
}

/// List every feature.
fn Features() {

	Header("Available Features");

	println!();

	println!("Core Features:");

	println!(concat!(
		"  tauri_ipc          - Enable Tauri IPC ",

		"communication",
	));

	println!(concat!(
		"  wind_services      - Enable Wind service ",

		"integration",
	));

	println!(concat!(
		"  mountain_providers - Enable Mountain provider ",

		"integration",
	));

	println!();

	println!("Compatibility Features:");

	println!(concat!(
		"  electron_polyfills - Enable Electron API ",

		"polyfills",
	));

	println!(concat!(
		"  vscode_protocols   - Enable VSCode protocol ",

		"handlers",
	));

	println!();

	println!("Development Features:");

	println!(concat!(
		"  webview_panels       - Enable webview panel ",

		"support",
	));

	println!(concat!(
		"  integrated_terminal  - Enable integrated ",

		"terminal",
	));

	println!(concat!(
		"  language_servers     - Enable language server ",

		"support",
	));

	println!(concat!(
		"  debugger_integration - Enable debugger ",

		"integration",
	));

	println!(concat!(
		"  source_control       - Enable source control ",

		"integration",
	));

	println!(concat!(
		"  extension_host       - Enable extension host ",

		"support",
	));

	println!(concat!(
		"  remote_development   - Enable remote development ",

		"support",
	));
}

/// The three-line heading every table opens with.
fn Header(Title:&str) {

	println!("========================================");

	println!("{}", Title);

	println!("========================================");
}
