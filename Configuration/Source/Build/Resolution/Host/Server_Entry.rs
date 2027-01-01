//! # Build::Resolution::Host::Server_Entry: The bundled `serve.js` resource path the server launcher probes

/// The bundled `serve.js` resource path the server launcher probes
/// (`Server/Target/Microsoft/VSCode/serve.js`), taken from the `Tauri-Server`
/// host entries.
pub fn Fn() -> String {

	Common::Bundle::ResourceTable::Collect::From_Host("Tauri-Server")
		.Rows
		.into_iter()
		.find(|Row| Row.Destination.ends_with("/serve.js"))
		.map(|Row| Row.Destination)
		.unwrap_or_default()
}

use crate::Build::Resolution::Host::{
	Resolution::HostResolution as Resolution,
};

use self::Fn as Server_Entry;
