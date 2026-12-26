//! # Console::Dispatch::Surface::IPC: IPC surface: channels, proxies, services, routes
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `ipc` Console
//!   command: IPC surface: channels, proxies, services, routes.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// IPC surface: channels, proxies, services, routes.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Channels = M!(crate::Build::Contract::Fact::Read::Fn(&Path, "channels", Store::Contract::Channel::Read) |> Default);

	let Proxies = M!(crate::Build::Contract::Fact::Read::Fn(&Path, "proxies", Store::Contract::Proxy::Read) |> Default);

	let Services = M!(crate::Build::Contract::Fact::Read::Fn(&Path, "services", Store::Contract::Service::Read) |> Default);

	let Routes = M!(Store::Contract::Route::Read(&Path) |> Default);

	let Routed = Routes.iter().filter(|Each| Each.State == "Routed").count();

	println!(
		"ipc: channels {} proxies {} services {} routes {} ({} routed)",

		Channels.len(),

		Proxies.len(),

		Services.len(),

		Routes.len(),

		Routed
	);

	for Each in Proxies.iter().take(12) {
		println!(
			"  proxy {:<32} interface={} side={}",

			Each.ID, Each.Interface, Each.Side
		);
	}

	Ok(())
}

use std::path::Path;
