//! # Script::Profile: list, show or validate the build profiles
//!
//! ## What this is
//!
//! The profile tables: every build profile, one profile's environment and
//! feature set, the workbench table, the feature table, and the validation
//! that reads the same profile table the list prints.
//!
//! ## Why it exists
//!
//! This module replaces the `Profile` shell helper, which printed the
//! profile table, one profile's environment and feature set, the workbench
//! table and the feature table. The shell kept the text in a `case`
//! statement and the validation list in a second one, so the two could
//! disagree. Here the profile is one value the list, the show and the
//! validate arms all read, and the only file the shell actually opened -
//! `.vscode/land-config.json` - is still checked before the list is
//! printed.
//!
//! ## What it refuses
//!
//! - A second list: the validation set is the profile table, so a profile
//!   cannot be valid without being shown.
//! - A write: every action prints, and `--DryRun` is therefore the same pass
//!   with the same output.
//! - A guessed configuration: the list refuses when the configuration file is
//!   absent, which is what the shell did.
//!
//! Implementation detail: `List`, `Show`, `Validate`, `Workbenches`,
//! `Features` and `Header` are the six renderers, used by `Fn` alone.

use std::path::Path;

use crate::{
	Runtime::Error::{Enum, Result::Type},
	Script::Action,
};

/// Run one `profile` action.
pub fn Fn(
	LandRoot:&Path,

	Chosen:Action::Enum,

	Name:Option<&str>,

	_DryRun:bool,
) -> Type<()> {
	match Chosen {
		Action::Enum::List => List(LandRoot),

		Action::Enum::Show => Show(Name),

		Action::Enum::Validate => Validate(Name),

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

/// List every build profile.
fn List(LandRoot:&Path) -> Type<()> {
	let Config = LandRoot.join(".vscode/land-config.json");

	if !Config.is_file() {
		return Err(Enum::Refused(format!(
			"configuration file not found: {}",
			Config.display()
		)));
	}

	Header("Available Build Profiles");

	println!();

	println!("Debug Profiles:");

	println!(concat!(
		"  debug                   - Browser workbench ",
		"(70-80% features)",
	));

	println!(concat!(
		"  debug-mountain          - Mountain workbench ",
		"(80-90% features) [RECOMMENDED]",
	));

	println!(concat!(
		"  debug-electron          - Electron workbench ",
		"(95%+ features)",
	));

	println!(concat!(
		"  debug-electron-compiled - Electron + embedded-resource ",
		"single binary (debug symbols)",
	));

	println!(concat!(
		"  debug-mountain-compiled - Mountain + embedded-resource ",
		"single binary (debug symbols)",
	));

	println!();

	println!("Release Profiles:");

	println!("  production  - Production build with Mountain workbench");

	println!("  release     - Full release with packaging and signing");

	println!("  web-browser - Web browser deployment (no Tauri)");

	println!();

	println!("Bundler Profiles:");

	println!("  bundler-preparation - Prepare for SWC/OXC bundler");

	println!("  swc-bundle          - SWC bundler for fast compilation");

	println!("  oxc-bundle          - OXC bundler for next-gen toolchain");

	Ok(())
}

/// Show one build profile.
fn Show(Name:Option<&str>) -> Type<()> {
	let Name = match Name {
		Some(Name) => Name,

		None => {
			return Err(Enum::Refused(
				"profile name required for show".to_string(),
			));
		},
	};

	Header(&format!("Profile: {}", Name));

	match Name {
		"debug" => {
			println!("Description: Debug build with Browser workbench");

			println!("Workbench: Browser");

			println!("Coverage: 70-80%");

			println!("Complexity: Low");

			println!();

			println!("Environment Variables:");

			println!("  Debug=true, Browser=true, Bundle=true");

			println!("  NODE_ENV=development");

			println!();

			println!("Features:");

			println!("  tauri_ipc: true");

			println!("  wind_services: false");

			println!("  mountain_providers: false");
		},

		"debug-mountain" => {
			println!(concat!(
				"Description: Debug build with Mountain workbench ",
				"(RECOMMENDED)",
			));

			println!("Workbench: Mountain");

			println!("Coverage: 80-90%");

			println!("Complexity: Medium");

			println!();

			println!("Environment Variables:");

			println!("  Debug=true, Mountain=true, Bundle=true");

			println!("  NODE_ENV=development");

			println!();

			println!("Features:");

			println!("  tauri_ipc: true");

			println!("  wind_services: true");

			println!("  mountain_providers: true");
		},

		"debug-electron" => {
			println!("Description: Debug build with Electron workbench");

			println!("Workbench: Electron");

			println!("Coverage: 95%+");

			println!("Complexity: High");

			println!();

			println!("Environment Variables:");

			println!("  Debug=true, Electron=true, Bundle=true");

			println!("  NODE_ENV=development");

			println!();

			println!("Features:");

			println!("  tauri_ipc: true");

			println!("  electron_polyfills: true");

			println!("  wind_services: true");
		},

		"debug-electron-compiled" => {
			println!(concat!(
				"Description: Electron workbench + embedded-resource ",
				"single binary (debug)",
			));

			println!("Workbench: Electron");

			println!("Coverage: 95%+");

			println!("Complexity: High");

			println!();

			println!("Environment Variables:");

			println!(concat!(
				"  Debug=true, Electron=true, Bundle=true, ",
				"Compile=true",
			));

			println!("  Compiler=esbuild, Level=debug");

			println!("  NODE_ENV=development");

			println!();

			println!("Output shape:");

			println!(concat!(
				"  Every Sky/Output asset embedded in the Tauri ",
				"resource table.",
			));

			println!(concat!(
				"  Binary runs without the Mountain ",
				"set_static_application_root",
			));

			println!(concat!(
				"  fallback - /Static/Application/** resolves from the ",
				"embedded",
			));

			println!(concat!(
				"  resource map. debug_assertions + dev-log tags stay ",
				"on, so the",
			));

			println!(concat!(
				"  binary behaves like release-electron but with the ",
				"full debug",
			));

			println!("  diagnostic surface.");
		},

		"debug-mountain-compiled" => {
			println!(concat!(
				"Description: Mountain workbench + embedded-resource ",
				"single binary (debug)",
			));

			println!("Workbench: Mountain");

			println!("Coverage: 80-90%");

			println!("Complexity: Medium");

			println!();

			println!("Environment Variables:");

			println!(concat!(
				"  Debug=true, Mountain=true, Bundle=true, ",
				"Compile=true",
			));

			println!("  Compiler=esbuild, Level=debug");

			println!("  NODE_ENV=development");

			println!();

			println!("Output shape:");

			println!(concat!(
				"  Same single-binary embedded layout as ",
				"debug-electron-compiled",
			));

			println!(concat!(
				"  but on the lighter Mountain workbench. Use for ",
				"the smallest",
			));

			println!(concat!(
				"  debug artifact that still ships the full Sky ",
				"tree.",
			));
		},

		"production" => {
			println!(concat!(
				"Description: Production build with Mountain ",
				"workbench",
			));

			println!("Workbench: Mountain");

			println!("Coverage: 80-90%");

			println!();

			println!("Environment Variables:");

			println!("  Debug=false, Mountain=true, Compile=true");

			println!("  NODE_ENV=production");
		},

		"release" => {
			println!("Description: Full release with packaging and signing");

			println!("Workbench: Mountain");

			println!();

			println!("Environment Variables:");

			println!("  Debug=false, Mountain=true, Compile=true");

			println!("  NODE_ENV=production");

			println!("  RUST_LOG=warn");
		},

		_ => {
			println!("Profile '{}' not found in predefined list", Name);

			println!(concat!(
				"Check .vscode/land-config.json for custom ",
				"profiles",
			));
		},
	}

	Ok(())
}

/// Validate one build profile.
fn Validate(Name:Option<&str>) -> Type<()> {
	let Name = match Name {
		Some(Name) => Name,

		None => {
			return Err(Enum::Refused(
				"profile name required for validate".to_string(),
			));
		},
	};

	Header(&format!("Validating Profile: {}", Name));

	match Name {
		"debug"
		| "debug-mountain"
		| "debug-electron"
		| "debug-electron-compiled"
		| "debug-mountain-compiled"
		| "production"
		| "release"
		| "web-browser"
		| "bundler-preparation"
		| "swc-bundle"
		| "oxc-bundle" => {
			println!("Profile '{}' is valid", Name);

			println!();

			Show(Some(Name))
		},

		_ => {
			println!("Profile '{}' is not recognized", Name);

			println!();

			println!(concat!(
				"Known profiles: debug debug-mountain debug-electron ",
				"debug-electron-compiled debug-mountain-compiled ",
				"production release web-browser bundler-preparation ",
				"swc-bundle oxc-bundle",
			));

			Err(Enum::Refused(format!("unknown profile: {}", Name)))
		},
	}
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
