//! # Console::Dispatch::Inventory: what VSCode exposes (derived facts) vs what Land implements (routes/capabilities/features)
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

use std::path::Path;

/// What VSCode exposes (derived facts) vs what Land implements
/// (routes/capabilities/features).
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Commands = M!(crate::Build::Fact::Read(&Path, "commands", Store::Command::Read) |> Default).len();

	let Services = M!(crate::Build::Fact::Read(&Path, "services", Store::Service::Read) |> Default).len();

	let Channels = M!(crate::Build::Fact::Read(&Path, "channels", Store::Channel::Read) |> Default).len();

	let Schemas = M!(crate::Build::Fact::Read(&Path, "schemas", Store::Schema::Read) |> Default).len();

	let Proxies = M!(crate::Build::Fact::Read(&Path, "proxies", Store::Proxy::Read) |> Default).len();

	let Conditions = M!(Store::Condition::Read(&Path) |> Default).len();

	let Routes = M!(Store::Route::Read(&Path) |> Default);

	let Routed = Routes.iter().filter(|Each| Each.State == "Routed").count();

	let Stub = Routes.iter().filter(|Each| Each.State == "Stub").count();

	let Capabilities = M!(Store::Capability::Read(&Path) |> Default);

	let Compiled = Capabilities.iter().filter(|Each| Each.Compiled).count();

	let Features = M!(Store::Feature::Read(&Path) |> Default);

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
