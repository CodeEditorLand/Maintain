//! # Script::Command::Profile::Tables::Features: List every feature.

/// List every feature.
pub(crate) fn Fn() {
	crate::Script::Command::Profile::Tables::Header::Fn("Available Features");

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

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Configuration,
	Script::Contract::Action,
};
