//! # Console::Dispatch::Surface::Position: derived position: derived vs modelled vs implemented per family
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `position`
//!   Console command: derived position: derived vs modelled vs implemented per
//!   family.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Derived position: derived vs modelled vs implemented per family.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	// The stored Position table (derived by Position::Derive) answers
	// first; the live computation below is the fallback before it has
	// been written.
	let Rows = M!(Store::Lifecycle::Position::Read(&Path) |> Default);

	if !Rows.is_empty() {
		println!("position: derived -> modelled -> implemented");

		for One in &Rows {
			let Pct = if One.Discovered > 0 {
				One.Implemented as f64 * 100.0 / One.Discovered as f64
			} else {
				0.0
			};

			println!(
				"  {:<12} derived {:<6} implemented {:<4} ({:.2}%)",

				One.Family, One.Discovered, One.Implemented, Pct
			);
		}

		return Ok(());
	}

	let Commands = M!(crate::Build::Contract::Fact::Read::Fn(&Path, "commands", Store::Contract::Command::Read) |> Default).len();

	let Services = M!(crate::Build::Contract::Fact::Read::Fn(&Path, "services", Store::Contract::Service::Read) |> Default).len();

	let Channels = M!(crate::Build::Contract::Fact::Read::Fn(&Path, "channels", Store::Contract::Channel::Read) |> Default).len();

	let Proxies = M!(crate::Build::Contract::Fact::Read::Fn(&Path, "proxies", Store::Contract::Proxy::Read) |> Default).len();

	let Schemas = M!(crate::Build::Contract::Fact::Read::Fn(&Path, "schemas", Store::Contract::Schema::Read) |> Default).len();

	let Routes = M!(Store::Contract::Route::Read(&Path) |> Default).len();

	let Routed = M!(Store::Contract::Route::Read(&Path) |> Default)
		.iter()
		.filter(|Each| Each.State == "Routed")
		.count();

	let Capabilities = M!(Store::Contract::Capability::Read(&Path) |> Default);

	let Machines = M!(Store::Lifecycle::Machine::Read(&Path) |> Default).len();

	println!("position: derived -> modelled -> implemented");

	for (Family, Derived, Implemented) in [
		("commands", Commands, Routes),

		("services", Services, Capabilities.len()),

		("channels", Channels, 0),

		("proxies", Proxies, 0),

		("schemas", Schemas, 0),

		("machines", 0, Machines),
	] {
		let Pct = if Derived > 0 {
			Implemented as f64 * 100.0 / Derived as f64
		} else {
			0.0
		};

		println!(
			"  {:<10} derived {:<6} implemented {:<4} ({:.2}%)",

			Family, Derived, Implemented, Pct
		);
	}

	println!(
		"  routes {} routed {} compiled capabilities {}",

		Routes,

		Routed,

		Capabilities.iter().filter(|Each| Each.Compiled).count()
	);

	Ok(())
}

use std::path::Path;
