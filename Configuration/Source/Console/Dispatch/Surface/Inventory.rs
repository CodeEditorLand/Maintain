//! # Console::Dispatch::Surface::Inventory: what VSCode exposes (derived facts) vs what Land implements (routes/capabilities/features)
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `inventory`
//!   Console command: what VSCode exposes (derived facts) vs what Land
//!   implements (routes/capabilities/features).
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// What VSCode exposes (derived facts) vs what Land implements
/// (routes/capabilities/features).
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Commands = M!(crate::Build::Contract::Fact::Read::Fn(&Path, "commands", Store::Contract::Command::Read) |> Default).len();

	let Services = M!(crate::Build::Contract::Fact::Read::Fn(&Path, "services", Store::Contract::Service::Read) |> Default).len();

	let Channels = M!(crate::Build::Contract::Fact::Read::Fn(&Path, "channels", Store::Contract::Channel::Read) |> Default).len();

	let Schemas = M!(crate::Build::Contract::Fact::Read::Fn(&Path, "schemas", Store::Contract::Schema::Read) |> Default).len();

	let Proxies = M!(crate::Build::Contract::Fact::Read::Fn(&Path, "proxies", Store::Contract::Proxy::Read) |> Default).len();

	let Conditions =
		M!(Store::Contract::Condition::Read(&Path) |> Default).len();

	let Routes = M!(Store::Contract::Route::Read(&Path) |> Default);

	let Routed = Routes.iter().filter(|Each| Each.State == "Routed").count();

	let Stub = Routes.iter().filter(|Each| Each.State == "Stub").count();

	let Capabilities = M!(Store::Contract::Capability::Read(&Path) |> Default);

	let Compiled = Capabilities.iter().filter(|Each| Each.Compiled).count();

	let Features = M!(Store::Contract::Feature::Read(&Path) |> Default);

	let Typed = Features.iter().filter(|Each| !Each.Type.is_empty()).count();

	println!("inventory: what VSCode exposes -> what Land has");

	println!(
		"  derived   commands {}  services {}  channels {}  schemas \
		 {}  proxies {}  conditions {}",
		Commands, Services, Channels, Schemas, Proxies, Conditions
	);

	println!(
		"  authored  routes {} ({} routed, {} stub)  capabilities {} \
		 ({} compiled)  features {} ({} typed)",
		Routes.len(),

		Routed,

		Stub,

		Capabilities.len(),

		Compiled,

		Features.len(),

		Typed
	);

	println!(
		"  coverage  routes {:.2}% of commands, capabilities {} of {} \
		 services",
		(if Commands > 0 {
			Routes.len() as f64 * 100.0 / Commands as f64
		} else {
			0.0
		}),

		Capabilities.len(),

		Services
	);

	Ok(())
}

use std::path::Path;
