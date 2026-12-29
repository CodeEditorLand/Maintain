//! # Script::Command::Profile::Tables::Workbenches: List every workbench.

/// List every workbench.
pub(crate) fn Fn() {
	crate::Script::Command::Profile::Tables::Header::Fn(
		"Available Workbenches",
	);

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

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Configuration,
	Script::Contract::Action,
};
